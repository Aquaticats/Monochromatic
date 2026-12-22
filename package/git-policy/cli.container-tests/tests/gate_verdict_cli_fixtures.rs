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
