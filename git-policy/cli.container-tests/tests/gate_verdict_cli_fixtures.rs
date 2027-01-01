use monochromatic_empty_home as _;

mod support;

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;
use std::process::Output;

use serde_json::Value;
use support::absolute_path;
use support::assert_refusal_message;
use support::fixture_cases;
use support::materialize_input;
use support::read_fixture;
use support::scratch_dir;
use support::strings;

fn install_fake_systemctl(
    root: &Path,
    unit_state: &str,
) -> String {
    let bin_directory = root.join("fake-bin");
    let runtime_directory = root.join("runtime");
    fs::create_dir_all(&bin_directory).expect("fake bin directory is made");
    fs::create_dir_all(&runtime_directory).expect("runtime directory is made");
    let script_path = bin_directory.join("systemctl");
    let script: String = format!(
        "#!/bin/sh\nprintf 'ActiveState={}\\nInvocationID=fixture-invocation\\n'\n",
        unit_state
    );
    fs::write(&script_path, script).expect("fake systemctl is written");
    let mut permissions = fs::metadata(&script_path)
        .expect("fake systemctl metadata reads")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&script_path, permissions).expect("fake systemctl is executable");
    return bin_directory.to_string_lossy().into_owned();
}

fn run_verdict_cli(
    root: &Path,
    fake_bin: &str,
    arguments: &[String],
) -> Output {
    let existing_path: String = std::env::var("PATH").unwrap_or_default();
    let path_value: String = if existing_path.is_empty() {
        fake_bin.to_string()
    } else {
        format!("{}:{}", fake_bin, existing_path)
    };
    let runtime_directory: String = root.join("runtime").to_string_lossy().into_owned();
    return Command::new(env!("CARGO_BIN_EXE_gate_verdict"))
        .args(arguments)
        .current_dir(root)
        .env("PATH", path_value)
        .env("HOME", root)
        .env("XDG_RUNTIME_DIR", runtime_directory)
        .env_remove("DBUS_SESSION_BUS_ADDRESS")
        .output()
        .expect("gate verdict binary starts");
}

#[test]
fn verdict_cli_fixture_cases_match() {
    let fixture: Value = read_fixture("verdict-cli.json");
    for case in fixture_cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let scratch = scratch_dir("verdict-cli");
        materialize_input(scratch.path(), input);
        let log_path: String = absolute_path(
            scratch.path(),
            input["logPath"].as_str().expect("logPath input"),
        );
        let unit_state: &str = input
            .get("fakeUnitState")
            .and_then(Value::as_str)
            .unwrap_or("inactive");
        let fake_bin: String = install_fake_systemctl(scratch.path(), unit_state);
        let arguments: Vec<String> = strings(&input["args"])
            .into_iter()
            .map(|argument| {
                if argument == "@LOG@" {
                    return log_path.clone();
                }
                return argument;
            })
            .collect();
        let output: Output =
            run_verdict_cli(scratch.path(), fake_bin.as_str(), arguments.as_slice());
        let status: i64 = match output.status.code() {
            Some(code) => i64::from(code),
            None => -1,
        };
        assert_eq!(
            status,
            expected["status"].as_i64().expect("status expectation"),
            "fixture {name} status"
        );
        let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
        assert_refusal_message(
            stdout.as_str(),
            expected["stdout"].as_str().expect("stdout expectation"),
            scratch.path(),
        );
        let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
        assert_refusal_message(
            stderr.as_str(),
            expected["stderr"].as_str().expect("stderr expectation"),
            scratch.path(),
        );
    }
}

/// Run the verdict command with only the given directory on `PATH`.
fn run_verdict_cli_with_sealed_path(
    root: &Path,
    fake_bin: &Path,
    arguments: &[String],
) -> Output {
    let runtime_directory = root.join("runtime");
    fs::create_dir_all(&runtime_directory).expect("runtime directory is made");
    return Command::new(env!("CARGO_BIN_EXE_gate_verdict"))
        .args(arguments)
        .current_dir(root)
        .env_clear()
        .env("PATH", fake_bin)
        .env("HOME", root)
        .env("XDG_RUNTIME_DIR", runtime_directory)
        .output()
        .expect("gate verdict binary starts");
}

/// Write one executable stand-in named systemctl under a disposable bin folder.
fn install_systemctl_script(
    bin_directory: &Path,
    script: &str,
) {
    fs::create_dir_all(bin_directory).expect("fake bin directory is made");
    let script_path = bin_directory.join("systemctl");
    fs::write(&script_path, script).expect("fake systemctl is written");
    let mut permissions = fs::metadata(&script_path)
        .expect("fake systemctl metadata reads")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&script_path, permissions).expect("fake systemctl is executable");
}

/// Build the command line that asks about one unit with a bounded wait.
fn unit_wait_arguments(
    root: &Path,
    unit: &str,
) -> Vec<String> {
    let log_path: String = root.join("gate.log").to_string_lossy().into_owned();
    return vec![
        String::from("--unit"),
        unit.to_string(),
        log_path,
        String::from("60"),
    ];
}

/// A missing systemctl binary is refused once with an actionable sentence,
/// not a panic.
#[test]
fn gate_verdict_reports_missing_systemctl_without_panicking() {
    let scratch = scratch_dir("gate-verdict-missing-systemctl");
    let fake_bin = scratch.path().join("fake-bin");
    fs::create_dir_all(&fake_bin).expect("empty fake bin directory is made");
    let arguments = unit_wait_arguments(scratch.path(), "gpc-gate-probe");
    let output =
        run_verdict_cli_with_sealed_path(scratch.path(), fake_bin.as_path(), arguments.as_slice());
    assert_eq!(
        output.status.code(),
        Some(1),
        "a missing systemctl is a refusal"
    );
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        !stderr.contains("panicked"),
        "stderr must not carry a panic: {stderr}"
    );
    assert!(
        stderr.contains("could not inspect user unit gpc-gate-probe"),
        "stderr names the unit: {stderr}"
    );
    assert!(
        stderr.contains("spawn systemctl ENOENT"),
        "stderr names the failed start: {stderr}"
    );
    assert_eq!(
        stderr.matches("spawn systemctl ENOENT").count(),
        1,
        "the failed start is named once: {stderr}"
    );
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    assert!(
        !stdout.contains("stopped without a verdict"),
        "a failed inspection never reads as an ended unit: {stdout}"
    );
}

/// A systemctl that runs and fails is refused with its stderr once and never read as an absent unit.
#[test]
fn gate_verdict_reports_failed_systemctl_with_its_stderr_once() {
    let scratch = scratch_dir("gate-verdict-failed-systemctl");
    let fake_bin = scratch.path().join("fake-bin");
    install_systemctl_script(
        fake_bin.as_path(),
        "#!/bin/sh\nprintf 'ActiveState=active\\nInvocationID=inv-123\\n'\nprintf 'distinct-systemctl-refusal\\n' >&2\nexit 1\n",
    );
    let arguments = unit_wait_arguments(scratch.path(), "gpc-gate-probe");
    let output =
        run_verdict_cli_with_sealed_path(scratch.path(), fake_bin.as_path(), arguments.as_slice());
    assert_eq!(
        output.status.code(),
        Some(1),
        "a failed systemctl is a refusal"
    );
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        !stderr.contains("panicked"),
        "stderr must not carry a panic: {stderr}"
    );
    assert!(
        stderr.contains("could not inspect user unit gpc-gate-probe"),
        "stderr names the unit: {stderr}"
    );
    assert!(
        stderr.contains("systemctl show failed"),
        "stderr names the failed execution: {stderr}"
    );
    assert_eq!(
        stderr.matches("distinct-systemctl-refusal").count(),
        1,
        "the child's stderr is shown once: {stderr}"
    );
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    assert!(
        !stdout.contains("stopped without a verdict"),
        "a failed inspection never reads as an ended unit: {stdout}"
    );
}

/// A successful systemctl that reports no properties is an absent unit,
/// not a refusal.
#[test]
fn gate_verdict_reads_an_absent_unit_as_stopped() {
    let scratch = scratch_dir("gate-verdict-absent-unit");
    let fake_bin = scratch.path().join("fake-bin");
    install_systemctl_script(
        fake_bin.as_path(),
        "#!/bin/sh\nprintf 'ActiveState=\\nInvocationID=\\n'\n",
    );
    let arguments = unit_wait_arguments(scratch.path(), "gpc-gate-probe");
    let output =
        run_verdict_cli_with_sealed_path(scratch.path(), fake_bin.as_path(), arguments.as_slice());
    assert_eq!(
        output.status.code(),
        Some(1),
        "an ended unit ends the wait as no verdict"
    );
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    assert!(
        stdout.contains("unit gpc-gate-probe stopped without a verdict"),
        "stdout reports the unit stopped: {stdout}"
    );
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(stderr.is_empty(), "an absent unit is no refusal: {stderr}");
}
