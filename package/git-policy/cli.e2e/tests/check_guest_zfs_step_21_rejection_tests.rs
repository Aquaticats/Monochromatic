//! Environment and missing-archive rejection cases for the ZFS step 21 guest driver.
//! Why:
//!  The child environment helper and the archive-read failure have their own captured or discriminating assertions,
//!  split here to keep each Rust test source below the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! environmentAGuestDriversChildIsGiven();
//! await buildInGuest({ chosen });
//! ```
#[path = "check_guest_zfs_step_21_support/check_guest_zfs_step_21_fixture_support.rs"]
mod support_fixture;
#[path = "check_guest_zfs_step_21_support/check_guest_zfs_step_21_case_folder_support.rs"]
mod support_case_folder;
#[path = "check_guest_zfs_step_21_support/check_guest_zfs_step_21_recording_support.rs"]
mod support_recording;
#[path = "check_guest_zfs_step_21_support/check_guest_zfs_step_21_snapshot_support.rs"]
mod support_snapshot;
#[path = "check_guest_zfs_step_21_support/check_guest_zfs_step_21_tree_support.rs"]
mod support_tree;
use git_policy_cli_e2e::check_guest_zfs_step_21_cli::select_step21_command;
use git_policy_cli_e2e::check_guest_zfs_step_21_constants::DEFAULT_GUEST_NAME;
use git_policy_cli_e2e::check_guest_zfs_step_21_steps::run_selected_step;
use serde_json::Value;
use std::path::Path;

/// Normalize every string inside one JSON value.
fn normalize_value_local(value: &Value, case_dir: &Path) -> Value {
    match value {
        Value::String(text) => return Value::String(support_fixture::normalize_text(text.as_str(), case_dir)),
        Value::Array(items) => {
            let mut normalized: Vec<Value> = Vec::new();
            for item in items {
                normalized.push(normalize_value_local(item, case_dir));
            }
            return Value::Array(normalized);
        }
        Value::Object(members) => {
            let mut normalized: serde_json::Map<String, Value> = serde_json::Map::new();
            for (key, item) in members {
                normalized.insert(key.clone(), normalize_value_local(item, case_dir));
            }
            return Value::Object(normalized);
        }
        _ => return value.clone(),
    }
}

/// Build one JSON object from owned field pairs.
fn object_of_owned_local(pairs: Vec<(String, Value)>) -> Value {
    let mut map: serde_json::Map<String, Value> = serde_json::Map::new();
    for (key, value) in pairs {
        map.insert(key, value);
    }
    return Value::Object(map);
}

/// Check the child environment helper against the captured cases.
/// What:
///  `child_environment_cases_match_captured` calls `guest_child_environment` with fixed inherited maps and compares variables and created folders.
/// Why:
///  It proves `CHECK_HOME` and session-place removal match the TypeScript helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of fixture('child-environment.json').cases) expect(await environmentOf(c.input.env)).toEqual(c.expected);
/// ```
#[test]
fn child_environment_cases_match_captured() {
    // Load the child environment corpus.
    // Why: Both the unset and set cases are captured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const corpus = fixture('child-environment.json');
    // ```
    let corpus: Value = support_fixture::fixture("child-environment.json");
    let cases: &Vec<Value> = corpus["cases"]
        .as_array()
        .expect("environment cases are an array");
    // Guard against an empty corpus.
    // Why: A loop over no cases would prove nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cases.length === 0) throw new Error('empty corpus');
    // ```
    assert!(!cases.is_empty(), "environment corpus has cases");
    for test_case in cases {
        // Read the case name and expected record.
        // Why: Failure messages name the case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const name = test_case.name;
        // ```
        let name: &str = test_case["name"].as_str().expect("case name");
        // Create the disposable folder.
        // Why: `CHECK_HOME` paths must stay under test scratch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const caseDir = freshCase();
        // ```
        let scratch: tempfile::TempDir = support_case_folder::fresh_case();
        let case_dir: &Path = scratch.path();
        // Materialize the environment pairs.
        // Why: The captured CHECK_HOME value carries `<case>`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const env = Object.fromEntries(Object.entries(input.env).map(([k, v]) => [k, materialize(v, caseDir)]));
        // ```
        let mut pairs: Vec<(String, String)> = vec![
            (String::from("PATH"), String::from("/usr/bin:/bin")),
            (String::from("HOME"), String::from("/fixture/home")),
        ];
        for (key, value) in support_fixture::environment_pairs(&test_case["input"]["env"]) {
            let materialized: String = support_fixture::materialize_text(value.as_str(), case_dir);
            pairs.push((key, materialized));
        }
        // Find the optional CHECK_HOME value.
        // Why: The helper reads that one word to choose the check-home branch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const checkHome = env.CHECK_HOME;
        // ```
        let check_home: Option<String> = pairs
            .iter()
            .find(|(key, _value)| return key == "CHECK_HOME")
            .map(|(_key, value)| return value.clone());
        // Build the expected answer record from the helper's result.
        // Why: The fixture records kind and sorted variables.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const given = await environmentAGuestDriversChildIsGiven();
        // ```
        let actual_answer: Value = match git_policy_cli_e2e::check_guest_zfs_step_21_environment::guest_child_environment(
            check_home.as_deref(),
            pairs.as_slice(),
        )
        .expect("check home folders are made")
        {
            // An unset check home leaves the process environment standing.
            // Why: The fixture records only the kind word.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'this-run-named-none' };
            // ```
            None => support_fixture::object_of(vec![(
                "kind",
                Value::String(String::from("this-run-named-none")),
            )]),
            // A set check home returns the complete variable map.
            // Why: The fixture compares every variable with paths normalized.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'this-run-named-a-home', variables };
            // ```
            Some(variables) => {
                // Build the normalized variable object.
                // Why: The fixture records variable names and values.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const variables = Object.fromEntries(pairs);
                // ```
                let normalized: Value = normalize_value_local(
                    &object_of_owned_local(
                        variables
                            .into_iter()
                            .map(|(key, value)| return (key, Value::String(value)))
                            .collect(),
                    ),
                    case_dir,
                );
                support_fixture::object_of(vec![
                    ("kind", Value::String(String::from("this-run-named-a-home"))),
                    ("variables", normalized),
                ])
            }
        };
        // Compare the helper's answer with the captured one.
        // Why: Both kinds and every variable must agree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(actualAnswer).toEqual(test_case.expected.answer);
        // ```
        assert_eq!(actual_answer, test_case["expected"]["answer"], "environment answer {name}");
        // Compare the folder tree below CHECK_HOME.
        // Why: The helper makes seven folders and tightens the runtime folder to 0700.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(captureTree(join(caseDir, 'check-home'))).toEqual(test_case.expected.checkHome);
        // ```
        let check_home_tree: Value =
            support_tree::capture_tree(case_dir.join("check-home").as_path(), case_dir);
        assert_eq!(
            check_home_tree, test_case["expected"]["checkHome"],
            "environment folder tree {name}"
        );
    }
}

/// A build with no archive refuses before stamping or pushing.
/// What:
///  `build_without_a_subject_archive_refuses` runs the build step when no stand-in wrote `subject.tar.gz`.
/// Why:
///  It is a discriminating error path whose OS wording differs between Node and Rust and is therefore not in the corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await expect(buildInGuest(...)).rejects.toThrow(/subject\.tar\.gz/);
/// ```
#[test]
fn build_without_a_subject_archive_refuses() {
    // Create a disposable case folder.
    // Why: The build creates a log folder and snapshot inside it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caseDir = freshCase();
    // ```
    let scratch: tempfile::TempDir = support_case_folder::fresh_case();
    let case_dir: &Path = scratch.path();
    // Build a runner whose tar stand-in exits zero without writing an archive.
    // Why: The next step's read of `subject.tar.gz` must fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const runner = new RecordingRunner({ tar: [{ status: 0 }] });
    // ```
    let answers: Value = support_fixture::object_of(vec![(
        "tar",
        Value::Array(vec![support_fixture::object_of(vec![("status", Value::from(0))])]),
    )]);
    let mut runner: support_recording::RecordingRunner = support_recording::RecordingRunner::new(&answers);
    // Select the build step with a parsed command line.
    // Why: The test runs the same selection and dispatcher as the binary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = ['build', '--name', 'guest-a', '--log-dir', join(caseDir, 'logs'), '--backend', 'ovh'];
    // ```
    let log_dir: String =
        git_policy_cli_container_tests::guest_script_host_paths::join_posix(&[
            case_dir.to_string_lossy().into_owned(),
            String::from("logs"),
        ]);
    let argv: Vec<String> = vec![
        String::from("build"),
        String::from("--name"),
        String::from("guest-a"),
        String::from("--log-dir"),
        log_dir.clone(),
        String::from("--backend"),
        String::from("ovh"),
    ];
    let selected = select_step21_command(
        argv.as_slice(),
        None,
        DEFAULT_GUEST_NAME,
        log_dir.as_str(),
    )
    .expect("build command selects");
    // Run the step over the tiny package root and recording runner.
    // Why: The snapshot copies,
    // then the missing archive read refuses before any push.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = await runSelectedStep(selected, runner, reporter);
    // ```
    let package: std::path::PathBuf = support_snapshot::write_tiny_package_root(case_dir);
    let provider_directory: std::path::PathBuf = case_dir.join("provider-records");
    let mut reporter: support_recording::CollectingReporter = support_recording::CollectingReporter::default();
    let result = run_selected_step(
        &selected.options,
        &selected.backend,
        package.as_path(),
        provider_directory.as_path(),
        &mut runner,
        &mut reporter,
    );
    // Check the refusal names the missing archive after the snapshot push calls.
    // Why: The snapshot helper calls tar and `mvm push` before the digest reads the file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(result.error.message).toContain('subject.tar.gz');
    // expect(runner.calls.map((c) => c.program)).toEqual(['tar', 'mvm']);
    // ```
    let refusal = result.expect_err("missing archive is refused");
    assert!(
        refusal.message().contains("subject.tar.gz"),
        "refusal names the archive: {}",
        refusal.message()
    );
    let programs: Vec<&str> = runner
        .calls
        .iter()
        .map(|call| return call.program.as_str())
        .collect();
    assert_eq!(programs, vec!["tar", "mvm"], "calls stop after the snapshot push");
    let calls: Value = support_tree::calls_value(runner.calls.as_slice(), case_dir);
    assert_eq!(calls.as_array().map(Vec::len), Some(2), "two snapshot calls");
    let tree: Value = support_tree::capture_tree(Path::new(log_dir.as_str()), case_dir);
    assert_eq!(tree["exists"], Value::Bool(true), "log folder exists");
    assert_eq!(reporter.stdout_text(), "", "missing archive stdout");
    assert_eq!(reporter.stderr_text(), "", "missing archive stderr");
}
