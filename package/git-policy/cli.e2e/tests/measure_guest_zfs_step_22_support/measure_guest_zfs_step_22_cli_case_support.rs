//! What:
//!  One captured CLI case runner for the step 22 reference tests.
//! Why:
//!  It builds the case environment,
//!  runs the Rust driver and compares every captured outcome.

/// The machine records a driver called as a library reads.
#[path = "../machine_records_of_a_case/a_library_call_reads_this_cases_machine_records.rs"]
mod machine_records;

use super::fixture_support::{
    fresh_case,
    materialize,
    normalize_text,
    object_of,
    string_list,
};
use super::reporting_support::{
    RecordingReporter,
    check_home_value,
    directory_value,
};
use super::runner_support::RecordingRunner;
use super::scenario_support::{
    Scenario,
    scenario_of,
};
use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_e2e::measure_guest_zfs_step_22::{
    Step22DriverConfig,
    parse_driver_options,
    run_driver,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Write one small placeholder tree for every wrapper snapshot entry.
pub fn tiny_package_root(case_root: &Path) -> PathBuf {
    let root: PathBuf = case_root.join("package-source");
    for crate_entries in CRATE_ENTRIES {
        for name in crate_entries.names {
            let entry_path: PathBuf = root.join(crate_entries.crate_folder).join(name);
            let is_file: bool = name.contains('.') || *name == "build.rs";
            if let Some(parent) = entry_path.parent() {
                fs::create_dir_all(parent).expect("snapshot parent folder");
            }
            if is_file {
                fs::write(entry_path.as_path(), b"source\n").expect("snapshot file");
            } else {
                fs::create_dir_all(entry_path.as_path()).expect("snapshot folder");
                fs::write(entry_path.join("snapshot-placeholder.txt"), b"source\n")
                    .expect("snapshot placeholder file");
            }
        }
    }
    return root;
}

/// Run one captured CLI case against the Rust driver.
pub fn run_cli_case(case: &Value) {
    let name: String = case["name"].as_str().expect("case name").to_owned();
    let input: &Value = &case["input"];
    let expected: &Value = &case["expected"];
    let scratch: tempfile::TempDir = fresh_case(name.as_str());
    let case_root: PathBuf = scratch.path().to_path_buf();
    let check_home: bool = input["checkHome"].as_bool().expect("checkHome flag");
    let guest_home_path: PathBuf = if check_home {
        case_root.join("check-home/home")
    } else {
        case_root.join("home")
    };
    fs::create_dir_all(case_root.join("home").as_path()).expect("home folder exists");
    let materialized_input: Value = materialize(input, case_root.as_path());
    let argv: Vec<String> = string_list(&materialized_input["argv"]);
    if let Some(setup) = materialized_input["setup"].as_object()
        && let Some(files) = setup.get("driverHomeFiles").and_then(Value::as_object)
    {
        let driver_home: PathBuf = if check_home {
            case_root.join("check-home/home")
        } else {
            case_root.join("home")
        };
        for (relative, content) in files {
            let destination: PathBuf = driver_home.join(relative);
            if let Some(parent) = destination.parent() {
                fs::create_dir_all(parent).expect("setup parent folder");
            }
            fs::write(
                destination.as_path(),
                content.as_str().unwrap_or("").as_bytes(),
            )
            .expect("setup file is written");
        }
    }
    let scenario: Scenario = scenario_of(input);
    let package_root: PathBuf = tiny_package_root(case_root.as_path());
    let mut runner: RecordingRunner = RecordingRunner::new(
        case_root.clone(),
        guest_home_path,
        scenario,
    );
    let mut reporter: RecordingReporter = RecordingReporter {
        stdout_lines: Vec::new(),
        stderr_lines: Vec::new(),
    };
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    environment.insert(
        String::from("HOME"),
        case_root.join("home").to_string_lossy().into_owned(),
    );
    if check_home {
        environment.insert(
            String::from("CHECK_HOME"),
            case_root.join("check-home").to_string_lossy().into_owned(),
        );
    }
    if let Some(backend) = input["backend"].as_str() {
        environment.insert(String::from("MVM_BACKEND"), backend.to_owned());
    }
    machine_records::a_library_call_reads_this_cases_machine_records(
        case_root.join("home").as_path(),
        None,
    );
    let default_log_dir: String = materialize(
        &Value::String(String::from(
            "<case>/package/git-policy/cli/target/step-22-guest-logs",
        )),
        case_root.as_path(),
    )
    .as_str()
    .expect("default log dir")
    .to_owned();
    let config: Step22DriverConfig = Step22DriverConfig {
        default_name: String::from("zfs-step-22-measurements"),
        default_log_dir: default_log_dir.clone(),
        package_root,
        process_home: case_root.join("home").to_string_lossy().into_owned(),
        environment,
    };
    let outcome: Result<(), GuestScriptRefusal> =
        run_driver(argv.as_slice(), &config, &mut runner, &mut reporter);
    let actual_result: Value = match &outcome {
        Ok(()) => object_of(vec![("ok", Value::Bool(true))]),
        Err(error) => object_of(vec![
            ("ok", Value::Bool(false)),
            (
                "error",
                object_of(vec![
                    ("name", Value::String(error.name().to_owned())),
                    (
                        "message",
                        Value::String(normalize_text(error.message(), case_root.as_path())),
                    ),
                ]),
            ),
        ]),
    };
    assert_eq!(actual_result, expected["result"], "{name} result");
    assert_eq!(
        Value::Array(runner.calls.clone()),
        expected["calls"],
        "{name} calls"
    );
    let actual_stdout: String = if reporter.stdout_lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", reporter.stdout_lines.join("\n"))
    };
    let actual_stderr: String = if reporter.stderr_lines.is_empty() {
        String::new()
    } else {
        format!("{}\n", reporter.stderr_lines.join("\n"))
    };
    assert_eq!(
        Value::String(actual_stdout),
        expected["stdout"],
        "{name} stdout"
    );
    assert_eq!(
        Value::String(actual_stderr),
        expected["stderr"],
        "{name} stderr"
    );
    let chosen: git_policy_cli_e2e::measure_guest_zfs_step_22::Step22Options =
        parse_driver_options(
            argv.as_slice(),
            "zfs-step-22-measurements",
            default_log_dir.as_str(),
        );
    let log_dir_path: PathBuf = PathBuf::from(chosen.log_dir.as_str());
    let actual_log_dir: Value = directory_value(
        log_dir_path.as_path(),
        case_root.as_path(),
        true,
        true,
        true,
    );
    assert_eq!(actual_log_dir, expected["logDir"], "{name} logDir");
    let host_shared_dir: PathBuf = if check_home {
        case_root
            .join("check-home/home")
            .join(".local/share/mvm/vms")
            .join(chosen.name.as_str())
            .join("shared")
    } else {
        case_root
            .join("home")
            .join(".local/share/mvm/vms")
            .join(chosen.name.as_str())
            .join("shared")
    };
    assert_eq!(
        directory_value(
            host_shared_dir.as_path(),
            case_root.as_path(),
            true,
            false,
            false,
        ),
        expected["hostSharedFiles"],
        "{name} hostSharedFiles"
    );
    assert_eq!(
        directory_value(
            case_root.join("machine-files").as_path(),
            case_root.as_path(),
            true,
            false,
            false,
        ),
        expected["machineFiles"],
        "{name} machineFiles"
    );
    if check_home {
        assert_eq!(
            check_home_value(case_root.join("check-home").as_path()),
            expected["checkHome"],
            "{name} checkHome"
        );
    }
}
