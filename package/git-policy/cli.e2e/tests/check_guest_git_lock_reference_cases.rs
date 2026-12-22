//! What:
//!  Replay the captured managed-Git-lock guest driver corpus through the Rust
//!  driver entry on disposable cases and inert native stand-ins.
//! Why:
//!  The captured JSON is the durable oracle for the driver's options,
//!  defaults,
//!  ordering,
//!  logs,
//!  refusals and output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const testCase of document.cases) expect(actual).toEqual(testCase.expected);
//! ```

#[path = "check_guest_git_lock_test_support/mod.rs"]
mod check_guest_git_lock_test_support;

#[path = "check_guest_git_lock_reference_support/mod.rs"]
mod check_guest_git_lock_reference_support;

/// What:
///  The driver's tested command line entry.
///  `run_driver_cli` returns the process exit code and writes to the recording
///  sink (sibling `main` would end the test process).
/// Why:
///  Each captured case runs through the same entry the binary calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await step(chosen);
/// ```
use git_policy_cli_e2e::check_guest_git_lock_cli::run_driver_cli;

/// What:
///  The runner that gives children the case's explicit environment.
///  `SupervisorProgramRunner::with_environment` isolates each case's home,
///  runtime and fixed PATH (sibling `new` would inherit the test's
///  environment).
/// Why:
///  No case reads or writes real user state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(program, args, { env: caseEnv });
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;

/// What:
///  The temporary directory helper for disposable cases under the crate's
///  target folder.
///  `TempDir` removes the case tree when the test ends (sibling a fixed path
///  would leave fixtures behind).
/// Why:
///  Every run gets a fresh fake package tree,
///  fixed bin folder and case folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtempSync(join(packageTarget, 'guest-managed-lock-'));
/// ```
use tempfile::TempDir;

/// What:
///  The filesystem and JSON value types used by the corpus loop.
///  These read the fixture and compare captured records (sibling String
///  comparisons would need hand-written normalizers per field).
/// Why:
///  The test compares outcomes,
///  output,
///  calls and file records with the captured JSON.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(path, 'utf8'));
/// ```
use serde_json::{
    Map,
    Value,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// The case loop's temporary root builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdirSync(join(target, 'guest-managed-lock-cases'));
/// ```
fn disposable_root() -> TempDir {
    let target_root: PathBuf = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(target_root.as_path()).expect("test target folder exists");
    return tempfile::tempdir_in(target_root.as_path()).expect("disposable root is created");
}

/// Replay every captured case and compare its complete record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const captured of document.cases) expect(record(captured.input)).toEqual(captured.expected);
/// ```
#[test]
fn captured_managed_lock_cli_cases_match_outcomes_outputs_calls_and_files() {
    let document: Value = check_guest_git_lock_reference_support::fixture_document();
    let cases: &Vec<Value> = document["cases"]
        .as_array()
        .expect("fixture cases are a list");
    let scratch: TempDir = disposable_root();
    let scratch_root: &Path = scratch.path();
    let fake_repo_root: PathBuf = scratch_root.join("copy");
    let package_root: PathBuf =
        check_guest_git_lock_reference_support::make_fake_package_root(fake_repo_root.as_path());
    let fixed_bin: PathBuf = check_guest_git_lock_test_support::prepare_fixed_bin(
        scratch_root.join("fixed-bin").as_path(),
    );
    let real_root: PathBuf = check_guest_git_lock_test_support::repository_worktree_root();
    let mut seen: usize = 0;
    for test_case in cases {
        let name: &str = check_guest_git_lock_reference_support::field(test_case, "name");
        let input: &Value = &test_case["input"];
        let case_dir: PathBuf = scratch_root.join("cases").join(name);
        fs::create_dir_all(case_dir.as_path()).expect("case folder exists");
        check_guest_git_lock_test_support::write_case_layout(
            case_dir.as_path(),
            input.get("standins"),
            input.get("providerRecords"),
            fake_repo_root.as_path(),
        );
        let arguments: Vec<String> = check_guest_git_lock_reference_support::argument_words(
            &input["argv"],
            case_dir.as_path(),
            fake_repo_root.as_path(),
        );
        let environment = check_guest_git_lock_reference_support::driver_environment(
            input.get("env"),
            case_dir.as_path(),
            fake_repo_root.as_path(),
            fixed_bin.as_path(),
        );
        let mut runner: SupervisorProgramRunner =
            SupervisorProgramRunner::with_environment(
                check_guest_git_lock_reference_support::environment_pairs(&environment),
            );
        let mut output =
            check_guest_git_lock_reference_support::RecordingDriverOutput::default();
        let exit_code: i32 = run_driver_cli(
            arguments.as_slice(),
            &environment,
            &mut runner,
            package_root.as_path(),
            &mut output,
        );
        let expected: &Value = &test_case["expected"];
        assert_eq!(
            i64::from(exit_code),
            expected["exitCode"].as_i64().expect("expected exit code is an integer"),
            "{name}: exit code"
        );
        assert_eq!(
            check_guest_git_lock_test_support::normalize_text(
                output.stdout.as_str(),
                case_dir.as_path(),
                fake_repo_root.as_path(),
                real_root.as_path(),
            ),
            expected["stdout"].as_str().expect("expected stdout is a string"),
            "{name}: standard output"
        );
        assert_eq!(
            check_guest_git_lock_test_support::normalize_text(
                output.stderr.as_str(),
                case_dir.as_path(),
                fake_repo_root.as_path(),
                real_root.as_path(),
            ),
            expected["stderr"].as_str().expect("expected stderr is a string"),
            "{name}: standard error"
        );
        assert_eq!(
            check_guest_git_lock_test_support::read_calls(
                case_dir.as_path(),
                fake_repo_root.as_path(),
                real_root.as_path(),
            ),
            expected["calls"],
            "{name}: stand-in calls"
        );
        assert_eq!(
            check_guest_git_lock_reference_support::collected_files(
                input,
                case_dir.as_path(),
                fake_repo_root.as_path(),
                real_root.as_path(),
            ),
            expected["files"],
            "{name}: inspected files"
        );
        seen = seen.saturating_add(1);
    }
    assert_eq!(seen, cases.len(), "every captured case ran");
    assert!(seen > 0, "fixture holds cases");
}

/// Check that an existing file at the log path refuses before any step runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdir(filePath, { recursive: true });
/// ```
#[test]
fn library_refuses_a_log_folder_that_is_a_file_before_running_a_step() {
    let scratch: TempDir = disposable_root();
    let scratch_root: &Path = scratch.path();
    let case_dir: PathBuf = scratch_root.join("case");
    check_guest_git_lock_test_support::write_case_layout(
        case_dir.as_path(),
        None,
        None,
        scratch_root,
    );
    let log_path: PathBuf = case_dir.join("logs");
    fs::write(log_path.as_path(), "occupied\n").expect("log path file is written");
    let fixed_bin: PathBuf = check_guest_git_lock_test_support::prepare_fixed_bin(
        scratch_root.join("fixed-bin").as_path(),
    );
    let arguments: Vec<String> = vec![
        String::from("pool"),
        String::from("--backend"),
        String::from("libvirt"),
        String::from("--log-dir"),
        log_path.to_string_lossy().into_owned(),
    ];
    let environment: std::collections::BTreeMap<String, String> =
        check_guest_git_lock_reference_support::driver_environment(
            None,
            case_dir.as_path(),
            scratch_root,
            fixed_bin.as_path(),
        );
    let mut runner: SupervisorProgramRunner = SupervisorProgramRunner::with_environment(
        check_guest_git_lock_reference_support::environment_pairs(&environment),
    );
    let mut output = check_guest_git_lock_reference_support::RecordingDriverOutput::default();
    let exit_code: i32 = run_driver_cli(
        arguments.as_slice(),
        &environment,
        &mut runner,
        scratch_root.join("package").as_path(),
        &mut output,
    );
    assert_eq!(exit_code, 1, "occupied log path exit code");
    assert_eq!(output.stdout, "", "occupied log path stdout");
    assert!(
        output.stderr.starts_with("Error: "),
        "refusal uses the plain error class: {}",
        output.stderr
    );
    assert!(
        output.stderr.contains("File exists"),
        "refusal names the occupied path: {}",
        output.stderr
    );
    assert!(
        !case_dir.join("standin-calls.jsonl").exists(),
        "no stand-in call was made"
    );
}

/// Check that missing and unusable provider records leave the cloud hostname.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// recordedProviderOf({ name }) === '';
/// ```
#[test]
fn library_uses_the_cloud_hostname_when_the_provider_record_is_absent_or_unusable() {
    let scratch: TempDir = disposable_root();
    let scratch_root: &Path = scratch.path();
    let fake_repo_root: PathBuf = scratch_root.join("copy");
    let package_root: PathBuf =
        check_guest_git_lock_reference_support::make_fake_package_root(fake_repo_root.as_path());
    let fixed_bin: PathBuf = check_guest_git_lock_test_support::prepare_fixed_bin(
        scratch_root.join("fixed-bin").as_path(),
    );
    let answers: Value =
        serde_json::from_str("[{\"status\":0}]").expect("stand-in answers are JSON");
    let cases: [(&str, Option<&str>); 3] = [
        ("missing", None),
        ("malformed", Some("{not json\n")),
        ("unknown", Some("{\"provider\":\"hetzner\"}\n")),
    ];
    for (label, provider_record) in cases {
        let case_dir: PathBuf = scratch_root.join("cases").join(label);
        let mut programs: Map<String, Value> = Map::new();
        programs.insert(String::from("mvm"), answers.clone());
        let standins: Value = Value::Object(programs);
        check_guest_git_lock_test_support::write_case_layout(
            case_dir.as_path(),
            Some(&standins),
            None,
            fake_repo_root.as_path(),
        );
        if let Some(content) = provider_record {
            let folder: PathBuf = case_dir.join("home/.local/share/mvm/provider-records");
            fs::create_dir_all(folder.as_path()).expect("provider folder is created");
            fs::write(
                folder.join(format!("{label}.json")),
                content,
            )
            .expect("provider record is written");
        }
        let log_path: PathBuf = case_dir.join("logs");
        let mut env_overrides: Map<String, Value> = Map::new();
        env_overrides.insert(
            String::from("MVM_BACKEND"),
            Value::String(String::from("local-beam-gcloud")),
        );
        let override_value: Value = Value::Object(env_overrides);
        let environment =
            check_guest_git_lock_reference_support::driver_environment(
                Some(&override_value),
                case_dir.as_path(),
                fake_repo_root.as_path(),
                fixed_bin.as_path(),
            );
        let arguments: Vec<String> = vec![
            String::from("pool"),
            String::from("--name"),
            label.to_owned(),
            String::from("--log-dir"),
            log_path.to_string_lossy().into_owned(),
        ];
        let mut runner: SupervisorProgramRunner = SupervisorProgramRunner::with_environment(
            check_guest_git_lock_reference_support::environment_pairs(&environment),
        );
        let mut output =
            check_guest_git_lock_reference_support::RecordingDriverOutput::default();
        let exit_code: i32 = run_driver_cli(
            arguments.as_slice(),
            &environment,
            &mut runner,
            package_root.as_path(),
            &mut output,
        );
        assert_eq!(exit_code, 0, "{label}: pool exit code");
        let calls: Value = check_guest_git_lock_test_support::read_calls(
            case_dir.as_path(),
            fake_repo_root.as_path(),
            scratch_root,
        );
        let script: &str = calls[0]["args"][5]
            .as_str()
            .expect("mvm exec carries the quoted command line");
        let expected_prefix: String =
            format!("test \"$(hostname)\" = mvm-{label} &&");
        assert!(
            script.contains(expected_prefix.as_str()),
            "{label}: cloud hostname is used: {script}"
        );
    }
}
