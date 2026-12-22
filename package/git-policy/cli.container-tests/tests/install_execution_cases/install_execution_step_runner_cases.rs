//! What:
//!  Replays `fixtures/install-execution/step-runner.json` against the Rust step
//!  runner with a native stand-in named `node`.
//! Why:
//!  Captured statuses,
//!  printed lines,
//!  combined output and step refusals are the oracle for the ported runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const item of stepRunnerFixture.cases) replayRunStep(item);
//! ```

/// Import the captured case readers and normalizers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { loadFixture, cases, caseInput, caseExpected, normalizeJsonValue } from './support.ts';
/// ```
use crate::install_execution_case_support::{
    case_expected,
    case_input,
    case_name,
    cases,
    load_fixture,
    normalize_json_value,
    object_value,
    string_field,
    string_list,
};
/// Import fixture directory and native stand-in link helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeStandInNodePrograms } from './stand-in-node-program-files-for-tests.ts';
/// ```
use crate::install_execution_fixture_programs::{
    link_stand_in,
    scratch_directory,
};
/// Import the real command runner and step runner function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await runStep(...)
/// ```
use git_policy_cli_container_tests::install_execution_command::RealInstallCommandRunner;
/// Import the step runner function under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // await runStep(...)
/// ```
use git_policy_cli_container_tests::install_execution_step_runner::run_step_with;
/// Import the planned step record and the runner seam under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runStep } from './native-install-step-runner.ts';
/// ```
use git_policy_cli_container_tests::installation_steps::InstallStep;
/// Import the JSON value tree for expected records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON fixture values
/// ```
use serde_json::Value;
/// Import `Duration` for each captured step deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // deadlineMilliseconds
/// ```
use std::time::Duration;

/// What:
///  `step_case_name` maps one captured case name to the stand-in script behavior.
/// Why:
///  The captured fixture records the script input as `<script>`,
///  and the native stand-in answers by the case's script behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepCaseName(name: string): string | undefined { ... }
/// ```
fn step_case_name(case: &str) -> Option<&'static str> {
    if case == "accepted-prints-summary-lines-from-both-streams" {
        return Some("ok");
    }
    if case == "accepted-no-marker-keeps-no-summary-line" {
        return Some("quiet");
    }
    if case == "rejected-step-status-nonzero" {
        return Some("failing");
    }
    if case == "rejected-step-times-out" {
        return Some("hanging");
    }
    if case == "rejected-step-killed-by-signal" {
        return Some("signal");
    }
    if case == "rejected-step-program-not-found" {
        return None;
    }
    panic!("unknown step-runner case {case}");
}

/// What:
///  `step_environment` builds the complete explicit environment for one step.
/// Why:
///  The child never reads this test process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stepEnvironment(root, stepCase): Record<string, string> { ... }
/// ```
fn step_environment(
    root: &str,
    step_case: Option<&str>,
) -> Vec<(String, String)> {
    // `environment` holds the explicit child variables.
    let mut environment: Vec<(String, String)> = vec![
        (
            String::from("PATH"),
            format!("{root}/bin:/usr/local/bin:/usr/bin:/bin"),
        ),
        (String::from("HOME"), format!("{root}/home")),
        (String::from("TMPDIR"), format!("{root}/tmp")),
        (
            String::from("INSTALL_EXECUTION_STAND_IN_DIR"),
            String::from(root),
        ),
    ];
    if let Some(case) = step_case {
        environment.push((
            String::from("INSTALL_EXECUTION_STAND_IN_STEP_CASE"),
            String::from(case),
        ));
    }
    return environment;
}

/// What:
///  `step_runner_corpus_matches_captured_cases` runs every captured step case.
/// Why:
///  Each accepted and rejected step-runner branch is held to the TypeScript
///  oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const item of stepRunnerFixture.cases) assert.deepEqual(actual, item.expected);
/// ```
#[test]
fn step_runner_corpus_matches_captured_cases() {
    // `fixture` is the committed step-runner corpus.
    let fixture: Value = load_fixture("step-runner.json");
    // `seen` counts the replayed cases.
    let mut seen: usize = 0;
    for item in cases(&fixture) {
        seen += 1;
        // `name` is the captured case name.
        let name: &str = case_name(item);
        // `input` borrows the case input.
        let input: &Value = case_input(item);
        // `directory` owns one disposable fixture root.
        let directory: tempfile::TempDir = scratch_directory("install-execution-step-");
        // `root` is that root's path text.
        let root: String = directory.path().to_string_lossy().into_owned();
        // `bin`, `home` and `tmp` are fixture folders.
        let bin: std::path::PathBuf = directory.path().join("bin");
        std::fs::create_dir_all(bin.as_path()).expect("the stand-in bin folder exists");
        std::fs::create_dir_all(directory.path().join("home").as_path())
            .expect("the fixture home exists");
        std::fs::create_dir_all(directory.path().join("tmp").as_path())
            .expect("the fixture tmp exists");
        link_stand_in(bin.as_path(), "node");
        // `script` is the placeholder script path the step name names.
        let script: std::path::PathBuf = directory.path().join("step-program.cjs");
        std::fs::write(script.as_path(), b"").expect("the inert script placeholder exists");
        // `script_text` is the script path text.
        let script_text: String = script.to_string_lossy().into_owned();
        // `program` is the captured program word.
        let program: String = String::from(string_field(input, "program"));
        // `args` replaces the script placeholder with the actual fixture path.
        let mut args: Vec<String> = Vec::new();
        for word in string_list(input.get("args").expect("the case holds args")) {
            if word == "<script>" {
                args.push(script_text.clone());
            } else {
                args.push(word);
            }
        }
        // `markers` owns the captured summary markers.
        let markers: Vec<String> =
            string_list(input.get("markers").expect("the case holds markers"));
        // `deadline` is the captured step bound.
        let deadline: Duration = Duration::from_millis(
            input
                .get("deadlineMilliseconds")
                .and_then(Value::as_u64)
                .expect("the case holds a deadline"),
        );
        // `step` is the planned step handed to the runner.
        let step: InstallStep = InstallStep {
            program,
            args,
            repository: root.clone(),
            markers,
        };
        // `environment` is the complete child environment.
        let environment: Vec<(String, String)> =
            step_environment(root.as_str(), step_case_name(name));
        // `printed` collects the runner's printed lines.
        let mut printed: Vec<String> = Vec::new();
        // `runner` runs the native stand-in child.
        let mut runner: RealInstallCommandRunner = RealInstallCommandRunner;
        // `result` is the combined output or the wrapped refusal.
        let result = {
            let mut print_line = |line: &str| {
                printed.push(line.to_owned());
            };
            run_step_with(
                &mut runner,
                &step,
                deadline,
                environment.as_slice(),
                &mut print_line,
            )
        };
        // `entries` builds the actual JSON record in the captured shape.
        let mut entries: Vec<(&str, Value)> = vec![(
            "printedLines",
            Value::Array(
                printed
                    .into_iter()
                    .map(Value::String)
                    .collect::<Vec<Value>>(),
            ),
        )];
        match result {
            Ok(value) => {
                entries.push(("value", Value::String(value)));
            }
            Err(error) => {
                entries.push((
                    "error",
                    object_value(vec![
                        ("name", Value::String(error.name().to_owned())),
                        ("message", Value::String(error.message().to_owned())),
                    ]),
                ));
            }
        }
        // `actual` is normalized with the fixture root placeholder.
        let actual: Value = normalize_json_value(&object_value(entries), root.as_str(), "");
        assert_eq!(actual, *case_expected(item), "{name}");
    }
    assert!(seen > 0, "captured step-runner cases ran");
}
