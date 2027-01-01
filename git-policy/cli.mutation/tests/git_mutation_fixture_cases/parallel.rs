//! What:
//!  Replay the captured parallel launch preparation cases against the Rust module.
//! Why:
//!  The gate image options,
//!  option parsing,
//!  printed lines,
//!  tooling exit status and unexpected failure must match the TypeScript wrapper.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(runWrapper(testCase.input), testCase.expected);
//! ```

/// Import the recording launcher stand-in and its input helpers.
use crate::parallel_recording_launcher::{
    RecordingLauncher,
    case_argv,
    recording_launcher,
};
/// Import the shared fixture field readers.
use crate::support::{
    assert_json_equal,
    environment_of,
    strings,
    text,
};
/// Import the gate image input record.
use git_policy_cli_mutation::git_mutation_gate_image_arguments::GitMutationGateImage;
/// Import the launcher functions and records under test.
use git_policy_cli_mutation::git_mutation_parallel_launch::{
    GitMutationLaunchOutcome,
    GitMutationLauncherError,
    GitMutationParallelInput,
    GitMutationPlantedLaunch,
    main_with,
    prepare_parallel_launch,
    run_parallel_launch_with,
};
/// Import the parsed JSON value type.
use serde_json::Value;
/// Import the sorted environment map.
use std::collections::BTreeMap;

/// Replay every captured parallel wrapper case.
#[test]
fn git_mutation_parallel_cases_match_the_typescript_capture() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../fixtures/git-mutation-options/parallel.json"
    ))
    .expect("the parallel fixture is JSON");
    let repository: &str = text(&fixture["gateImage"], "repository");
    let default_tag: &str = text(&fixture["gateImage"], "defaultTag");
    let planted_lines: Vec<String> = strings(&fixture["standIns"]["plantedLines"]);
    let planted_units: Vec<String> = strings(&fixture["standIns"]["plantedUnits"]);
    let planted_environment: Vec<String> = strings(&fixture["standIns"]["plantedEnvironment"]);
    let launch_lines: Vec<String> = strings(&fixture["standIns"]["launchLines"]);
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("the parallel fixture holds cases");
    for test_case in cases {
        let id: &str = text(test_case, "id");
        let input_fixture: &Value = &test_case["input"];
        let expected: &Value = &test_case["expected"];
        let mut environment: BTreeMap<String, String> = BTreeMap::new();
        environment.insert(
            String::from("PATH"),
            String::from("/work/path:/usr/bin:/bin"),
        );
        environment.insert(String::from("HOME"), String::from("/work"));
        environment.insert(String::from("FAKE_DIR"), String::from("/work"));
        for (name, value) in environment_of(&input_fixture["environment"]) {
            environment.insert(name, value);
        }
        let from_tag: String = match environment.get("GIT_POLICY_NATIVE_IMAGE_TAG") {
            Some(value) => value.clone(),
            None => String::from(default_tag),
        };
        let gate_image: GitMutationGateImage<'_> = GitMutationGateImage {
            repository,
            from_tag: from_tag.as_str(),
        };
        let log_directory: &str = if id == "unexpected mkdir error keeps its stack" {
            "/work/a-file"
        } else {
            "/work/logs"
        };
        let user_argv: Vec<String> =
            case_argv(strings(&input_fixture["args"]).as_slice(), log_directory);
        let input: GitMutationParallelInput<'_> = GitMutationParallelInput {
            user_argv: user_argv.as_slice(),
            environment: &environment,
            gate_image: &gate_image,
            home: "/work",
            package_directory: "/repo/package/mutation-test/cli-cargo-mutants",
            working_directory: "/work",
        };
        let expected_stderr: &str = text(expected, "stderr");
        let expected_stdout: &str = text(expected, "stdout");
        if expected_stderr.contains("    at ") {
            let error_line: &str = expected_stderr
                .lines()
                .find(|line| return line.starts_with("Error: "))
                .expect("the unexpected failure stack names its error");
            let message: String = String::from(
                error_line
                    .strip_prefix("Error: ")
                    .expect("the error line holds the Error prefix"),
            );
            let first_line: Vec<String> = expected_stdout.lines().map(String::from).collect();
            let host: RecordingLauncher = recording_launcher(
                first_line,
                None,
                Some(message.clone()),
                GitMutationPlantedLaunch {
                    lines: Vec::new(),
                    units: Vec::new(),
                    environment: Vec::new(),
                },
                GitMutationLaunchOutcome {
                    lines: Vec::new(),
                    exit_code: 0,
                },
            );
            let mut stdout: Vec<u8> = Vec::new();
            let mut stderr: Vec<u8> = Vec::new();
            let result = main_with(&host, &input, &mut stdout, &mut stderr);
            match result {
                Err(GitMutationLauncherError::Unexpected {
                    message: actual,
                }) => assert_eq!(actual, message, "{id}: unexpected message differs"),
                other => panic!("{id}: expected unexpected error, got {other:?}"),
            }
            assert_eq!(
                String::from_utf8(stdout).expect("stdout is UTF-8"),
                expected_stdout
            );
            assert!(
                stderr.is_empty(),
                "{id}: unexpected errors are not printed as tooling messages"
            );
            continue;
        }
        let ensure_lines: Vec<String> = if expected_stdout.is_empty() {
            Vec::new()
        } else {
            vec![String::from(
                expected_stdout
                    .lines()
                    .next()
                    .expect("stdout holds the image line"),
            )]
        };
        let ensure_error: Option<String> = if expected_stderr.starts_with("Nothing was started:") {
            Some(String::from(expected_stderr.trim_end_matches('\n')))
        } else {
            None
        };
        let host: RecordingLauncher = recording_launcher(
            ensure_lines,
            ensure_error,
            None,
            GitMutationPlantedLaunch {
                lines: planted_lines.clone(),
                units: planted_units.clone(),
                environment: planted_environment.clone(),
            },
            GitMutationLaunchOutcome {
                lines: launch_lines.clone(),
                exit_code: expected["status"].as_i64().expect("status is a number") as i32,
            },
        );
        let mut stdout: Vec<u8> = Vec::new();
        let mut stderr: Vec<u8> = Vec::new();
        let result = main_with(&host, &input, &mut stdout, &mut stderr);
        if expected["status"].as_i64() == Some(0) {
            assert_eq!(result.expect("a successful launch exits zero"), 0, "{id}");
            assert_eq!(
                String::from_utf8(stdout).expect("stdout is UTF-8"),
                expected_stdout,
                "{id}"
            );
            assert_eq!(
                String::from_utf8(stderr).expect("stderr is UTF-8"),
                expected_stderr,
                "{id}"
            );
            let plan_options = host.plan_options.borrow();
            assert_eq!(plan_options.len(), 2, "{id}: planning runs twice");
            let first_value: Value =
                serde_json::to_value(&plan_options[0]).expect("options serialize to JSON");
            assert_json_equal(&first_value, &expected["calls"]["planted"]["options"], id);
            let expected_extra: Vec<String> =
                strings(&expected["calls"]["planted"]["options"]["extraEnvironment"])
                    .into_iter()
                    .chain(planted_environment.iter().cloned())
                    .collect();
            let mut expected_second: Value = first_value.clone();
            expected_second["extraEnvironment"] =
                serde_json::to_value(&expected_extra).expect("extra environment serializes");
            assert_json_equal(
                &serde_json::to_value(&plan_options[1]).expect("options serialize to JSON"),
                &expected_second,
                id,
            );
            let launch_input = host.launch_input.borrow();
            let (plans, also_wait_for) = launch_input
                .as_ref()
                .expect("the launch records its inputs");
            assert_eq!(
                plans,
                &vec![String::from("plan-1")],
                "{id}: launch uses second plans"
            );
            assert_eq!(
                also_wait_for, &planted_units,
                "{id}: launch waits for planted units"
            );
            assert_eq!(
                *host.calls.borrow(),
                vec![
                    String::from("plan-0"),
                    String::from("ensure"),
                    String::from("mkdir"),
                    String::from("planted"),
                    String::from("plan-1"),
                    String::from("launch"),
                ],
                "{id}: effect order differs"
            );
        } else {
            assert_eq!(result.expect("a tooling rejection exits one"), 1, "{id}");
            assert_eq!(
                String::from_utf8(stdout).expect("stdout is UTF-8"),
                expected_stdout,
                "{id}"
            );
            assert_eq!(
                String::from_utf8(stderr).expect("stderr is UTF-8"),
                expected_stderr,
                "{id}"
            );
        }
    }
}

/// Check runtime directory forwarding and parser error classification.
#[test]
fn git_mutation_parallel_forwards_runtime_directory_and_classifies_parser_errors() {
    let host: RecordingLauncher = recording_launcher(
        vec![String::from("image line")],
        None,
        None,
        GitMutationPlantedLaunch {
            lines: Vec::new(),
            units: Vec::new(),
            environment: Vec::new(),
        },
        GitMutationLaunchOutcome {
            lines: Vec::new(),
            exit_code: 0,
        },
    );
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(String::from("HOME"), String::from("/work"));
    environment.insert(
        String::from("XDG_RUNTIME_DIR"),
        String::from("/run/user/1000"),
    );
    let gate_image: GitMutationGateImage<'_> = GitMutationGateImage {
        repository: "localhost/example",
        from_tag: "tag",
    };
    let user_argv: Vec<String> = vec![
        String::from("--task"),
        String::from("//p:t"),
        String::from("--tag-env"),
        String::from("IMG"),
        String::from("w"),
        String::from("a.rs"),
    ];
    let input: GitMutationParallelInput<'_> = GitMutationParallelInput {
        user_argv: user_argv.as_slice(),
        environment: &environment,
        gate_image: &gate_image,
        home: "/work",
        package_directory: "/repo",
        working_directory: "/work",
    };
    let mut stdout: Vec<u8> = Vec::new();
    let exit_code: i32 =
        run_parallel_launch_with(&host, &input, &mut stdout).expect("the launch succeeds");
    assert_eq!(exit_code, 0);
    let ensure_input = host.ensure_input.borrow();
    let (_, _, runtime_directory) = ensure_input
        .as_ref()
        .expect("the image check records its inputs");
    assert_eq!(runtime_directory.as_deref(), Some("/run/user/1000"));
    let bad_argv: Vec<String> = vec![String::from("--bogus")];
    let bad_input: GitMutationParallelInput<'_> = GitMutationParallelInput {
        user_argv: bad_argv.as_slice(),
        environment: &environment,
        gate_image: &gate_image,
        home: "/work",
        package_directory: "/repo",
        working_directory: "/work",
    };
    let prepared = prepare_parallel_launch(&bad_input);
    assert!(
        matches!(prepared, Err(GitMutationLauncherError::Unexpected { .. })),
        "a parser refusal is an unexpected error"
    );
    let mut stderr: Vec<u8> = Vec::new();
    let failed = main_with(&host, &bad_input, &mut stdout, &mut stderr);
    assert!(matches!(
        failed,
        Err(GitMutationLauncherError::Unexpected { .. })
    ));
    assert!(stderr.is_empty());
}
