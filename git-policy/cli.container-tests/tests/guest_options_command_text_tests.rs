//! Compare the ported command-line text,
//! detached scripts and shell cases with the captured fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('mvm-guest command-line fixtures', () => { ... });
//! ```

use monochromatic_empty_home as _;

// Share fixture loading, JSON summary and backend helpers.
pub mod guest_options_support;

// Import the command-line text functions under test.
use git_policy_cli_container_tests::guest_options_command_line::{
    DetachedScriptFiles,
    DoneStatus,
    GuestNameCheck,
    detached_script_files,
    done_status_of,
    ended_line_holds,
    guest_command_line,
    guest_seconds_of,
    seconds_of,
    shell_quote,
    step_start_record_path_of,
};
// Import the backend kind for the shell fixture.
use git_policy_cli_container_tests::guest_options_backend::GuestBackendKind;
// Import the shared program supervisor for the shell fixture cases.
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
// Import process and permission APIs for disposable shell fixtures.
use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::time::Duration;
// Import the timeout bounds compared by the launcher wait test.
use git_policy_cli_container_tests::guest_options_bounds::{
    HOST_COMMAND_TIMEOUT_MS,
    MILLISECONDS_PER_SECOND,
    STEP_START_RECORD_WAIT_SECONDS,
};
// Import the shared test helpers.
use guest_options_support::{
    backend_of_word,
    disposable_folder,
    fixture,
    name_check_of,
    object_of,
    string_array,
};
// Import Value for semantic JSON comparisons against fixtures.
use serde_json::Value;

/// Every captured command-line value and argument text matches the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of secondsCases) expect(secondsOf(c.input)).toBe(c.expected);
/// ```
#[test]
fn command_line_values_match_captured_cases() {
    // Load the command-line fixture and check whole-second rounding.
    let document: Value = fixture("command-line.json");
    for case in document["secondsCases"].as_array().expect("seconds cases") {
        let milliseconds: i64 = case["input"]["milliseconds"]
            .as_i64()
            .expect("milliseconds");
        assert_eq!(
            Value::from(seconds_of(milliseconds)),
            case["expected"],
            "secondsOf {milliseconds}"
        );
    }
    // Check shell quoting of every captured script.
    for case in document["quoteCases"].as_array().expect("quote cases") {
        let script: &str = case["input"]["script"].as_str().expect("script");
        let actual: String = shell_quote(script);
        assert_eq!(
            Value::from(actual.as_str()),
            case["expected"],
            "shellQuote {}",
            case["name"]
        );
    }
    // Check guest timeout seconds.
    for case in document["guestSecondsCases"]
        .as_array()
        .expect("guest seconds cases")
    {
        let milliseconds: i64 = case["input"]["timeoutMilliseconds"]
            .as_i64()
            .expect("timeout");
        assert_eq!(
            Value::from(guest_seconds_of(milliseconds)),
            case["expected"],
            "guestSecondsOf"
        );
    }
    // Check guest command lines for every backend.
    for case in document["guestCommandLineCases"]
        .as_array()
        .expect("guest command lines")
    {
        let backend = backend_of_word(case["input"]["kind"].as_str().expect("kind"));
        let name: &str = case["input"]["name"].as_str().expect("guest name");
        let timeout: i64 = case["input"]["timeoutMilliseconds"]
            .as_i64()
            .expect("timeout");
        let script: &str = case["input"]["script"].as_str().expect("script");
        let actual: String = guest_command_line(name, timeout, script, &backend);
        assert_eq!(
            Value::from(actual.as_str()),
            case["expected"],
            "guestCommandLine {}",
            case["name"]
        );
    }
    // Check start-record paths for every backend.
    for case in document["stepStartRecordCases"]
        .as_array()
        .expect("start record cases")
    {
        let backend = backend_of_word(case["input"]["kind"].as_str().expect("kind"));
        let log: &str = case["input"]["log"].as_str().expect("log");
        let actual: String = step_start_record_path_of(log, &backend);
        assert_eq!(
            Value::from(actual.as_str()),
            case["expected"],
            "stepStartRecordPathOf"
        );
    }
    // Check detached script text for every placement and backend.
    for case in document["detachedScriptCases"]
        .as_array()
        .expect("detached cases")
    {
        let mut backend = backend_of_word(case["input"]["kind"].as_str().expect("kind"));
        // Apply the fixture's optional action-word override.
        if !case["input"]["customActionWords"].is_null() {
            backend.action_words = Some(string_array(&case["input"]["customActionWords"]));
        }
        let name: &str = case["input"]["name"].as_str().expect("guest name");
        let script: &str = case["input"]["script"].as_str().expect("script");
        let log: &str = case["input"]["log"].as_str().expect("log");
        let timeout: i64 = case["input"]["timeoutMilliseconds"]
            .as_i64()
            .expect("timeout");
        let check: GuestNameCheck =
            name_check_of(case["input"]["nameCheck"].as_str().expect("name check"));
        let files: DetachedScriptFiles =
            detached_script_files(name, script, log, timeout, check, &backend);
        let actual: Value = object_of(vec![
            ("step", Value::from(files.step.as_str())),
            ("launch", Value::from(files.launch.as_str())),
        ]);
        assert_eq!(
            actual, case["expected"],
            "detachedScriptFiles {}",
            case["name"]
        );
    }
    // Check ended-line detection.
    for case in document["endedLineCases"]
        .as_array()
        .expect("ended line cases")
    {
        let text: &str = case["input"].as_str().expect("ended line text");
        assert_eq!(
            Value::Bool(ended_line_holds(text)),
            case["expected"],
            "endedLineHolds"
        );
    }
    // Check done-status parsing.
    for case in document["doneStatusCases"]
        .as_array()
        .expect("done status cases")
    {
        let text: &str = case["input"]["text"].as_str().expect("log text");
        let actual: Value = match done_status_of(text) {
            DoneStatus::Named(status) => object_of(vec![
                ("found", Value::Bool(true)),
                ("status", Value::from(status.as_str())),
            ]),
            DoneStatus::NotFound => object_of(vec![("found", Value::Bool(false))]),
        };
        assert_eq!(actual, case["expected"], "doneStatusOf {}", case["name"]);
    }
}

/// The shell cases prove quoting and step-file refusal behaviour against a real `sh`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answered = spawnSync('sh', ['-c', line], { encoding: 'utf8' });
/// ```
#[test]
fn shell_cases_match_captured_behaviour() {
    // Load the command-line fixture and borrow its shell cases.
    let document: Value = fixture("command-line.json");
    let shell = &document["shellCases"];
    // Run the quoted script through a real shell.
    let round_trip = &shell["quotedScriptRoundTrip"];
    let script: &str = round_trip["input"]["script"].as_str().expect("script");
    let quoted: String = shell_quote(script);
    let line: String = format!("sh -ec {quoted}");
    let mut command = Command::new("sh");
    command.arg("-c").arg(&line);
    let output = output_of_within_bound(&mut command, Duration::from_secs(5))
        .expect("shell round trip starts");
    let actual: Value = object_of(vec![
        ("status", Value::from(output.status.code().unwrap_or(-1))),
        (
            "stdout",
            Value::from(String::from_utf8_lossy(&output.stdout).as_ref()),
        ),
    ]);
    assert_eq!(actual, round_trip["expected"], "quotedScriptRoundTrip");
    // Run the two step-file cases in disposable folders.
    for fixture_name in ["stepFileOnAnotherMachine", "stepFileOnItsGuest"] {
        let case = &shell[fixture_name];
        let directory = disposable_folder();
        let shared = directory.path().join("shared");
        std::fs::create_dir_all(&shared).expect("shared fixture folder");
        // Write a stand-in hostname program with explicit owner-only mode.
        let hostname_path = directory.path().join("hostname");
        let machine_name: &str = case["input"]["machineName"].as_str().expect("machine name");
        let hostname_program: String = format!("#!/bin/sh\nprintf '%s\\n' '{machine_name}'\n");
        std::fs::write(&hostname_path, hostname_program).expect("write hostname stand-in");
        std::fs::set_permissions(&hostname_path, std::fs::Permissions::from_mode(0o700))
            .expect("hostname stand-in mode");
        // Build the step file and redirect its shared folder into the fixture.
        let name: &str = case["input"]["name"].as_str().expect("guest name");
        let step_script: &str = case["input"]["script"].as_str().expect("script");
        let log: &str = case["input"]["log"].as_str().expect("log");
        let timeout: i64 = case["input"]["timeoutMilliseconds"]
            .as_i64()
            .expect("timeout");
        let check: GuestNameCheck =
            name_check_of(case["input"]["nameCheck"].as_str().expect("name check"));
        let backend = git_policy_cli_container_tests::guest_options_backend::guest_backend_of(
            GuestBackendKind::Libvirt,
        );
        let files: DetachedScriptFiles =
            detached_script_files(name, step_script, log, timeout, check, &backend);
        let step_text: String = files
            .step
            .replace("/mnt/shared/", &format!("{}/", shared.display()));
        let step_path = shared.join(format!("{log}.step.sh"));
        std::fs::write(&step_path, step_text).expect("write step fixture");
        // Run the step file with the stand-in hostname first on PATH.
        let mut sh_command = Command::new("sh");
        sh_command
            .arg(&step_path)
            .env_clear()
            .env(
                "PATH",
                format!("{}:/usr/bin:/bin", directory.path().display()),
            )
            .env("LANG", "C.UTF-8");
        let step_output = output_of_within_bound(&mut sh_command, Duration::from_secs(5))
            .expect("step file shell starts");
        let log_path = shared.join(log);
        let log_text: String = match std::fs::read_to_string(&log_path) {
            Ok(text) => text,
            Err(_) => String::from("(the run left no log)"),
        };
        let step_actual: Value = object_of(vec![
            (
                "status",
                Value::from(step_output.status.code().unwrap_or(-1)),
            ),
            ("log", Value::from(log_text.as_str())),
        ]);
        assert_eq!(step_actual, case["expected"], "shell case {fixture_name}");
    }
}

/// The launcher removes an old start record before starting the step file and waits less than one host command bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(lines.indexOf('rm --force ...')).toBeLessThan(lines.findIndex((l) => l.startsWith('setsid nohup ')));
/// ```
#[test]
fn launcher_clears_old_start_record_first_and_waits_below_the_host_bound() {
    // Build a launcher with the launcher name check.
    let backend = backend_of_word("libvirt");
    let files: DetachedScriptFiles = detached_script_files(
        "issue-6612-guest",
        "true",
        "build.log",
        70_000,
        GuestNameCheck::Launcher,
        &backend,
    );
    // Find the record removal and the background start line.
    let lines: Vec<&str> = files.launch.lines().collect();
    let removal = lines
        .iter()
        .position(|line| return *line == "rm --force /mnt/shared/build.log.started");
    let start = lines
        .iter()
        .position(|line| return line.starts_with("setsid nohup "));
    // The removal comes before the start so a found record belongs to this attempt.
    assert!(
        removal.expect("rm line") < start.expect("setsid line"),
        "launch order"
    );
    // The wait stays under one host command bound's seconds.
    let host_bound_seconds: i64 = HOST_COMMAND_TIMEOUT_MS / MILLISECONDS_PER_SECOND;
    assert!(
        STEP_START_RECORD_WAIT_SECONDS < host_bound_seconds,
        "wait bound"
    );
}
