//! What:
//!  Runs captured cases and the real binary over one prepared disposable case folder.
//! Why:
//!  The library fixture cases and CLI caller tests share the same normalized record shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! return normalize({ outcome, stdout, stderr, calls, logs }, caseDir, repoRoot);
//! ```

use super::case::{
    driver_environment,
    environment_variables,
    materialized_text,
    prepare_case,
};
use super::fixture_io::{
    field,
    logs_value,
    materialize,
    normalize,
    object_of,
    read_calls,
    string_list,
};
use git_policy_cli_e2e::check_guest_slot_move_backend::{
    backend_words_for,
    resolve_backend,
};
use git_policy_cli_e2e::check_guest_slot_move_build::{
    CHECKOUT,
    CRATE_DIR,
    POOL,
    SBIN,
    build_detached,
    the_crate_build_script,
};
use git_policy_cli_e2e::check_guest_slot_move_cli::{
    parse_command_line,
    request_of,
};
use git_policy_cli_e2e::check_guest_slot_move_driver::run_check_guest_slot_move;
use git_policy_cli_e2e::check_guest_slot_move_error::CheckGuestSlotMoveError;
use git_policy_cli_e2e::check_guest_slot_move_output::CheckGuestSlotMoveOutput;
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_options_backend::GuestBackend;
use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use serde_json::Value;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The output lines captured from the library driver body.
/// Why:
///  A fixture comparison checks the exact stdout and stderr streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let stdout = ''; let stderr = '';
/// ```
#[derive(Default)]
pub struct CapturingOutput {
    /// Lines written to standard output,
    /// each ending with a newline.
    pub stdout: String,
    /// Lines written to standard error,
    /// each ending with a newline.
    pub stderr: String,
}

impl CheckGuestSlotMoveOutput for CapturingOutput {
    fn stdout_line(&mut self, line: &str) {
        self.stdout.push_str(line);
        self.stdout.push('\n');
    }

    fn stderr_line(&mut self, line: &str) {
        self.stderr.push_str(line);
        self.stderr.push('\n');
    }
}

/// Render an outcome record in the captured shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// result.ok ? { ok: true } : { ok: false, error: { name, message } };
/// ```
pub fn outcome_value(result: &Result<(), CheckGuestSlotMoveError>) -> Value {
    return match result {
        Ok(()) => object_of(vec![("ok", Value::Bool(true))]),
        Err(error) => object_of(vec![
            ("ok", Value::Bool(false)),
            (
                "error",
                object_of(vec![
                    ("name", Value::String(error.name().to_owned())),
                    ("message", Value::String(error.message().to_owned())),
                ]),
            ),
        ]),
    };
}

/// Render a string outcome record in the captured shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// result.ok ? { ok: true, value } : { ok: false, error };
/// ```
pub fn string_outcome_value(result: &Result<String, CheckGuestSlotMoveError>) -> Value {
    return match result {
        Ok(text) => object_of(vec![
            ("ok", Value::Bool(true)),
            ("value", Value::String(text.clone())),
        ]),
        Err(error) => object_of(vec![
            ("ok", Value::Bool(false)),
            (
                "error",
                object_of(vec![
                    ("name", Value::String(error.name().to_owned())),
                    ("message", Value::String(error.message().to_owned())),
                ]),
            ),
        ]),
    };
}

/// Normalize one completed case record against its disposable and repository paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalize(actual, caseDir, repoRoot);
/// ```
pub fn normalized(
    actual: &Value,
    case_dir: &Path,
    repo_root: &Path,
) -> Value {
    return normalize(actual, case_dir, repo_root);
}

/// Run one captured driver case through the library and return its normalized record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await runCheckGuestSlotMove(request, environment, runner, output);
/// return normalize({ outcome, stdout, stderr, calls, logs }, caseDir, repoRoot);
/// ```
pub fn run_driver_case(
    input: &Value,
    case_dir: &Path,
    repo_root: &Path,
) -> Value {
    prepare_case(input, case_dir, repo_root);
    let argv: Vec<String> = materialized_argv(input, case_dir, repo_root);
    let command = match parse_command_line(argv.as_slice()) {
        Ok(parsed) => parsed,
        Err(error) => panic!("driver fixture argv refused by clap: {error}"),
    };
    let request = request_of(&command);
    let environment = driver_environment(input, case_dir, repo_root);
    let mut runner = SupervisorProgramRunner::with_environment(environment_variables(
        input, case_dir, repo_root,
    ));
    let mut output = CapturingOutput::default();
    let result = run_check_guest_slot_move(&request, &environment, &mut runner, &mut output);
    let actual: Value = object_of(vec![
        ("outcome", outcome_value(&result)),
        ("stdout", Value::String(output.stdout)),
        ("stderr", Value::String(output.stderr)),
        ("calls", read_calls(case_dir)),
        ("logs", logs_value(case_dir)),
    ]);
    return normalized(&actual, case_dir, repo_root);
}

/// Run one captured build case through the library and return its normalized record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = await buildDetached({ chosen });
/// return normalize({ outcome, stdout: '', stderr: '', calls, logs }, caseDir, repoRoot);
/// ```
pub fn run_build_case(
    input: &Value,
    case_dir: &Path,
    repo_root: &Path,
) -> Value {
    prepare_case(input, case_dir, repo_root);
    let mode: &str = field(input, "mode");
    if mode == "build-info" {
        let outcome: Value = object_of(vec![
            ("ok", Value::Bool(true)),
            (
                "value",
                object_of(vec![
                    ("CRATE_DIR", Value::String(CRATE_DIR.to_owned())),
                    ("POOL", Value::String(POOL.to_owned())),
                    ("CHECKOUT", Value::String(CHECKOUT.to_owned())),
                    ("SBIN", Value::String(SBIN.to_owned())),
                    (
                        "buildScript",
                        Value::String(the_crate_build_script()),
                    ),
                ]),
            ),
        ]);
        let actual: Value = object_of(vec![
            ("outcome", outcome),
            ("stdout", Value::String(String::new())),
            ("stderr", Value::String(String::new())),
            ("calls", read_calls(case_dir)),
            ("logs", logs_value(case_dir)),
        ]);
        return normalized(&actual, case_dir, repo_root);
    }
    if mode != "build-detached" {
        panic!("unknown build fixture mode {mode}");
    }
    let chosen_value: &Value = &input["chosen"];
    let chosen = GuestChosen {
        name: field(chosen_value, "name").to_owned(),
        log_dir: materialized_text(&chosen_value["logDir"], case_dir, repo_root),
    };
    let environment = driver_environment(input, case_dir, repo_root);
    let backend_result: Result<GuestBackend, CheckGuestSlotMoveError> =
        resolve_backend(None, environment.backend_env_word.as_deref());
    let outcome: Value = match backend_result {
        Err(error) => string_outcome_value(&Err(error)),
        Ok(backend) => {
            let records: PathBuf = environment.records_directory();
            let words: GuestScriptBackendWords =
                backend_words_for(&backend, chosen.name.as_str(), records.as_path());
            let mut runner = SupervisorProgramRunner::with_environment(
                environment_variables(input, case_dir, repo_root),
            );
            let mut prepared: PreparedGuests = PreparedGuests::new();
            let result = build_detached(
                &mut runner,
                &backend,
                &words,
                &chosen,
                &mut prepared,
            );
            string_outcome_value(&result)
        }
    };
    let actual: Value = object_of(vec![
        ("outcome", outcome),
        ("stdout", Value::String(String::new())),
        ("stderr", Value::String(String::new())),
        ("calls", read_calls(case_dir)),
        ("logs", logs_value(case_dir)),
    ]);
    return normalized(&actual, case_dir, repo_root);
}

/// Find one named case in a fixture document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// document.cases.find((entry) => entry.name === name);
/// ```
pub fn find_case<'document>(
    document: &'document Value,
    name: &str,
) -> &'document Value {
    for item in document["cases"].as_array().expect("cases are a list") {
        if item["name"].as_str() == Some(name) {
            return item;
        }
    }
    panic!("fixture case {name} is missing");
}

/// Materialize the argv words of one fixture input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// input.argv.map((word) => replaceStrings(word, '<case>', caseDir));
/// ```
pub fn materialized_argv(
    input: &Value,
    case_dir: &Path,
    repo_root: &Path,
) -> Vec<String> {
    let raw: Value = input
        .get("argv")
        .cloned()
        .unwrap_or_else(|| return Value::Array(Vec::new()));
    return string_list(&materialize(&raw, case_dir, repo_root));
}

/// Run the real driver binary with an isolated environment over one disposable case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawnSync(process.execPath, [driver, ...argv], { cwd: caseDir, env });
/// ```
pub fn run_binary(
    argv: &[String],
    input: &Value,
    case_dir: &Path,
    repo_root: &Path,
) -> std::process::Output {
    prepare_case(input, case_dir, repo_root);
    let mut command: std::process::Command =
        std::process::Command::new(env!("CARGO_BIN_EXE_check_guest_slot_move"));
    command.args(argv);
    command.current_dir(case_dir);
    command.env_clear();
    command.envs(environment_variables(input, case_dir, repo_root));
    return command.output().expect("slot-state driver binary starts");
}
