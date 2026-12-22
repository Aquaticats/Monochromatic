//! What:
//!  Replays every captured driver case through the reusable Rust CLI module
//!  with the native stand-in and a disposable package root.
//! Why:
//!  Command ordering,
//!  paths,
//!  logs,
//!  stdout/stderr lines and single or multiple refusals are compared against
//!  the TypeScript corpus without starting a real guest or copying the checkout.

use super::support;

use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_options_backend::{
    guest_backend_of,
    kind_of,
};
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_e2e::check_guest_removal_lineage_arm_table::expected_markers;
use git_policy_cli_e2e::check_guest_removal_lineage_cli::{
    GuestRemovalLineageCliError,
    run_removal_lineage_cli,
};
use git_policy_cli_e2e::check_guest_removal_lineage_driver::{
    default_log_directory,
    hostname_of_run_backend,
};
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Build the log-folder record expected by the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ exists, ...(exists ? { mode } : {}), path });
/// ```
fn log_dir_record(log_dir: &Path) -> Value {
    // Record existence, mode when present and normalized path.
    // Why: The driver creates the folder with mode 0700 only after validation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exists = existsSync(logDir); return { exists, ...(exists ? { mode: modeOf(logDir) } : {}), path: logDir };
    // ```
    let exists: bool = log_dir.exists();
    let mut fields: Vec<(&str, Value)> = vec![
        ("exists", Value::Bool(exists)),
    ];
    if exists {
        fields.push(("mode", Value::String(support::mode_of(log_dir))));
    }
    fields.push((
        "path",
        Value::String(log_dir.to_string_lossy().into_owned()),
    ));
    return support::object_of(fields);
}

/// Run one fixture driver case through the library module and build its record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runDriverCase(testCase);
/// ```
fn run_library_case(
    test_case: &Value,
    full_markers: &[String],
) -> Value {
    // Make a disposable case folder, stand-in links, config and tiny snapshot root.
    // Why: The library replay uses the same captured inputs as the TypeScript probe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caseDir = mkdtemp(...); writeStandIn(...); const result = await runCli(...);
    // ```
    let name: &str = test_case["name"].as_str().expect("case name");
    let scratch: tempfile::TempDir = support::fresh_case(name);
    let case_dir: PathBuf = scratch.path().to_path_buf();
    support::write_standin_links(case_dir.as_path());
    let input: &Value = &test_case["input"];
    support::write_standin_config(case_dir.as_path(), input, full_markers);
    let argv_value: Value = support::materialize(&input["argv"], case_dir.as_path());
    let argv: Vec<String> = support::string_list(&argv_value);
    let backend_env: Option<String> = input["env"]["MVM_BACKEND"]
        .as_str()
        .map(|word| return word.to_owned());
    let package_root: PathBuf = support::tiny_package_root(case_dir.as_path());
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(support::environment_for(case_dir.as_path()));
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut reporter: support::RecordingReporter = support::RecordingReporter::default();
    let home: PathBuf = case_dir.join("home");
    // Run the CLI module and keep the typed error separately from reporter lines.
    // Why: The captured record stores error name/message apart from stdout/stderr.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let error; try { await run(); } catch (caught) { error = { name: caught.name, message: caught.message }; }
    // ```
    let failure: Option<GuestRemovalLineageCliError> = run_removal_lineage_cli(
        argv.as_slice(),
        backend_env.as_deref(),
        home.as_path(),
        None,
        package_root.as_path(),
        &mut runner,
        &mut prepared,
        &mut reporter,
    )
    .err();
    let mut fields: Vec<(&str, Value)> = vec![
        ("ok", Value::Bool(failure.is_none())),
    ];
    if let Some(error) = &failure {
        let named: (String, String) = match error {
            GuestRemovalLineageCliError::Usage(clap_error) => {
                (String::from("Usage"), clap_error.to_string())
            }
            GuestRemovalLineageCliError::Refusal(refusal) => {
                (refusal.name().to_owned(), refusal.message().to_owned())
            }
        };
        fields.push((
            "error",
            support::object_of(vec![
                ("name", Value::String(named.0)),
                ("message", Value::String(named.1)),
            ]),
        ));
    }
    fields.push(("stdout", Value::String(reporter.stdout)));
    fields.push(("stderr", Value::String(reporter.stderr)));
    fields.push(("calls", support::read_calls(case_dir.as_path())));
    // Find the effective log folder from the materialized arguments or default.
    // Why: The fixture records whether and how the driver created it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const logDir = argv.includes('--log-dir') ? join(caseDir, 'logs') : defaultLogDirectory();
    // ```
    let log_dir: PathBuf = match argv.iter().position(|word| return word == "--log-dir") {
        Some(at) => match argv.get(at.saturating_add(1)) {
            Some(path) => PathBuf::from(path),
            None => case_dir.join("logs"),
        },
        None => default_log_directory(),
    };
    fields.push(("logDir", log_dir_record(log_dir.as_path())));
    let (files, directories) = support::list_log_entries(log_dir.as_path());
    fields.push(("directories", Value::Array(directories)));
    fields.push(("files", Value::Array(files)));
    let actual: Value = support::normalize(&support::object_of(fields), case_dir.as_path());
    if !log_dir.starts_with(case_dir.as_path()) {
        let _removed = fs::remove_dir_all(log_dir.as_path());
    }
    return actual;
}

#[test]
fn virtual_provider_hostname_follows_the_recorded_provider() {
    // Write provider records in a disposable home and read the arm hostname.
    // Why: The arm script bakes in the virtual provider's concrete hostname.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // guestBackend().hostnameOf(name); // 'guest-a' for a libvirt record, 'mvm-guest-a' otherwise
    // ```
    let scratch: tempfile::TempDir = support::fresh_case("provider-hostname");
    let case_dir: PathBuf = scratch.path().to_path_buf();
    let home: PathBuf = case_dir.join("home");
    let records: PathBuf = home.join(".local/share/mvm/provider-records");
    fs::create_dir_all(records.as_path()).expect("provider records folder");
    let backend = guest_backend_of(kind_of("local-beam-gcloud").expect("virtual provider kind"));
    assert_eq!(
        hostname_of_run_backend(&backend, "guest-a", home.as_path(), None),
        "mvm-guest-a"
    );
    fs::write(records.join("guest-a.json"), "{\"provider\":\"libvirt\"}\n")
        .expect("libvirt provider record");
    assert_eq!(
        hostname_of_run_backend(&backend, "guest-a", home.as_path(), None),
        "guest-a"
    );
    fs::write(records.join("guest-a.json"), "{\"provider\":\"beam\"}\n")
        .expect("beam provider record");
    assert_eq!(
        hostname_of_run_backend(&backend, "guest-a", home.as_path(), None),
        "mvm-guest-a"
    );
    fs::write(records.join("guest-a.json"), "{\"provider\":\"gcloud\"}\n")
        .expect("gcloud provider record");
    assert_eq!(
        hostname_of_run_backend(&backend, "guest-a", home.as_path(), None),
        "mvm-guest-a"
    );
}

#[test]
fn driver_cases_match_the_reference_corpus() {
    // Compare every captured driver case end to end through the library entry.
    // Why: Options, backend order, commands, logs, output and multi-failure order are pinned.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const testCase of driver.cases) expect(runLibraryCase(testCase)).toEqual(testCase.expected);
    // ```
    let document: Value = support::fixture("driver.json");
    let markers: Vec<String> = expected_markers();
    let cases: &Vec<Value> = document["cases"].as_array().expect("driver cases");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name");
        let actual: Value = run_library_case(test_case, markers.as_slice());
        assert_eq!(
            actual, test_case["expected"],
            "driver case {name}"
        );
    }
}
