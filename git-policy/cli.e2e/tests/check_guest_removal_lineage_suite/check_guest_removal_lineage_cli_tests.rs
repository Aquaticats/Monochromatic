//! What:
//!  Real binary caller controls for the removal-lineage guest CLI.
//! Why:
//!  The `create`,
//!  `prepare`,
//!  `destroy`,
//!  validation and refusal paths run through the built executable and the captured inert stand-ins,
//!  and the shared clap parser rejects malformed flags before any command.

use super::support;

use git_policy_cli_e2e::check_guest_removal_lineage_arm_table::expected_markers;
use git_policy_cli_e2e::check_guest_removal_lineage_driver::default_log_directory;
use serde_json::Value;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};

/// Build the CLI environment for one case folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ ...environmentFor(caseDir), ...(input.env ?? {}) });
/// ```
fn command_environment(
    command: &mut Command,
    case_dir: &Path,
    input: &Value,
) {
    // Clear inherited variables and set only the case's disposable environment.
    // Why: No session bus or host user path can reach the binary or its children.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // command.env = { ...environmentFor(caseDir), ...input.env };
    // ```
    command.env_clear();
    for (key, value) in support::environment_for(case_dir) {
        command.env(key, value);
    }
    if let Some(environment) = input["env"].as_object() {
        for (key, value) in environment {
            if let Some(text) = value.as_str() {
                command.env(key, text);
            }
        }
    }
    command.current_dir(case_dir);
}

/// Run one captured fixture case through the real CLI binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// execFile(process.execPath, [driver, ...argv], { env });
/// ```
fn run_binary(
    case_dir: &Path,
    argv: &[String],
    input: &Value,
) -> std::process::Output {
    // Start the compiled CLI with null standard input and captured streams.
    // Why: Real CLI callers must receive the same exit status and diagnostics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return execFileSync(CLI, argv, { env, input: null });
    // ```
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_guest_removal_lineage"));
    command.args(argv);
    command.stdin(Stdio::null());
    command_environment(&mut command, case_dir, input);
    return command.output().expect("compiled CLI starts");
}

/// Build the log-folder record expected by the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ({ exists, ...(exists ? { mode } : {}), path });
/// ```
fn log_dir_record(log_dir: &Path) -> Value {
    // Record existence, mode when present and path text.
    // Why: Only a validated step creates the private log folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const exists = existsSync(logDir); return { exists, ...(exists ? { mode: modeOf(logDir) } : {}), path: logDir };
    // ```
    let exists: bool = log_dir.exists();
    let mut fields: Vec<(&str, Value)> = vec![("exists", Value::Bool(exists))];
    if exists {
        fields.push(("mode", Value::String(support::mode_of(log_dir))));
    }
    fields.push((
        "path",
        Value::String(log_dir.to_string_lossy().into_owned()),
    ));
    return support::object_of(fields);
}

/// Compare one real-binary case with the captured expected record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(actual).toEqual(testCase.expected);
/// ```
fn compare_binary_case(test_case: &Value) {
    // Make one disposable case and run its captured arguments through the binary.
    // Why: The caller path reads real process output rather than an in-memory reporter.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratch = freshCase(name); ... const output = spawnSync(...);
    // ```
    let name: &str = test_case["name"].as_str().expect("case name");
    let scratch: tempfile::TempDir = support::fresh_case(name);
    let case_dir: PathBuf = scratch.path().to_path_buf();
    support::write_standin_links(case_dir.as_path());
    let markers: Vec<String> = expected_markers();
    let input: &Value = &test_case["input"];
    support::write_standin_config(case_dir.as_path(), input, markers.as_slice());
    let argv_value: Value = support::materialize(&input["argv"], case_dir.as_path());
    let argv: Vec<String> = support::string_list(&argv_value);
    let output: std::process::Output = run_binary(case_dir.as_path(), argv.as_slice(), input);
    let expected: &Value = &test_case["expected"];
    let expected_ok: bool = expected["ok"].as_bool().expect("ok flag");
    assert_eq!(
        output.status.success(),
        expected_ok,
        "case {name} exit status"
    );
    if !expected_ok {
        assert_eq!(output.status.code(), Some(1), "case {name} refusal status");
    }
    let stdout: String = support::normalize(
        &Value::String(String::from_utf8_lossy(output.stdout.as_slice()).into_owned()),
        case_dir.as_path(),
    )
    .as_str()
    .expect("normalized stdout")
    .to_owned();
    let stderr_raw: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let stderr_normalized: String =
        support::normalize(&Value::String(stderr_raw.clone()), case_dir.as_path())
            .as_str()
            .expect("normalized stderr")
            .to_owned();
    assert_eq!(
        stdout,
        expected["stdout"].as_str().expect("stdout"),
        "case {name} stdout"
    );
    let expected_stderr: &str = expected["stderr"].as_str().expect("stderr");
    let reporter_stderr: String = if expected_ok {
        stderr_normalized
    } else {
        let error_name: &str = expected["error"]["name"].as_str().expect("error name");
        let error_message: &str = expected["error"]["message"]
            .as_str()
            .expect("error message");
        let diagnostic: String = format!("{error_name}: {error_message}\n");
        assert!(
            stderr_normalized.ends_with(diagnostic.as_str()),
            "case {name} diagnostic ends with the refused error: {stderr_normalized}"
        );
        let _ = stderr_raw;
        let length: usize = stderr_normalized.len().saturating_sub(diagnostic.len());
        match stderr_normalized.get(..length) {
            Some(prefix) => prefix.to_owned(),
            None => String::new(),
        }
    };
    assert_eq!(reporter_stderr, expected_stderr, "case {name} stderr");
    let log_dir: PathBuf = match argv.iter().position(|word| return word == "--log-dir") {
        Some(at) => match argv.get(at.saturating_add(1)) {
            Some(path) => PathBuf::from(path),
            None => case_dir.join("logs"),
        },
        None => default_log_directory(),
    };
    let (files, directories) = support::list_log_entries(log_dir.as_path());
    let actual: Value = support::normalize(
        &support::object_of(vec![
            ("ok", Value::Bool(expected_ok)),
            ("stdout", Value::String(stdout)),
            ("stderr", Value::String(expected_stderr.to_owned())),
            ("calls", support::read_calls(case_dir.as_path())),
            ("logDir", log_dir_record(log_dir.as_path())),
            ("directories", Value::Array(directories)),
            ("files", Value::Array(files)),
        ]),
        case_dir.as_path(),
    );
    let expected_sans_error: Value = {
        let mut map = expected.as_object().expect("expected object").clone();
        let _ = map.remove("error");
        Value::Object(map)
    };
    assert_eq!(actual, expected_sans_error, "case {name} record");
}

#[test]
fn compiled_cli_matches_captured_caller_cases() {
    // Run the selected non-run fixture cases through the real executable.
    // Why: CLI options, defaults, errors, calls and logs must match at the user boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of [...]) compareBinaryCase(driver.cases.find(c => c.name === name));
    // ```
    let document: Value = support::fixture("driver.json");
    let selected: [&str; 7] = [
        "no-backend-no-step",
        "unknown-backend-env",
        "unknown-step",
        "create-ovh",
        "prepare-libvirt-from-environment",
        "destroy-libvirt",
        "create-refused-in-all",
    ];
    for name in selected {
        let test_case: &Value = document["cases"]
            .as_array()
            .expect("driver cases")
            .iter()
            .find(|item| return item["name"].as_str() == Some(name))
            .expect("named driver case");
        compare_binary_case(test_case);
    }
}

#[test]
fn shared_clap_refuses_malformed_lines_before_running_a_step() {
    // Spawn the binary with an unknown backend, unknown flag and missing flag value.
    // Why: The accepted Rust CLI keeps the shared clap validation boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parse(['create', '--backend', 'hetzner'])).toThrow();
    // ```
    let scratch: tempfile::TempDir = support::fresh_case("clap-refusals");
    let case_dir: PathBuf = scratch.path().to_path_buf();
    support::write_standin_links(case_dir.as_path());
    let empty_input: Value = support::object_of(vec![("env", Value::Object(Default::default()))]);
    for (argv, expected_word) in [
        (vec!["create", "--backend", "hetzner"], "hetzner"),
        (vec!["create", "--no-such-flag"], "--no-such-flag"),
        (vec!["create", "--name"], "--name"),
    ] {
        let words: Vec<String> = argv.iter().map(|word| return (*word).to_owned()).collect();
        let output: std::process::Output =
            run_binary(case_dir.as_path(), words.as_slice(), &empty_input);
        assert_eq!(
            output.status.code(),
            Some(2),
            "clap usage status for {argv:?}"
        );
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert!(
            stderr.contains(expected_word),
            "clap names {expected_word}: {stderr}"
        );
        assert_eq!(
            support::read_calls(case_dir.as_path()),
            Value::Array(Vec::new())
        );
    }
}
