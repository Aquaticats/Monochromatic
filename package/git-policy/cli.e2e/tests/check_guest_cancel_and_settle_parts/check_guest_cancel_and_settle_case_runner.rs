//! What:
//!  Disposable case materialization and the recording runner for the guest cancel-and-settle reference tests.
//! Why:
//!  The corpus expects real stand-in calls,
//!  log files,
//!  folder modes and streams.
//!  This module builds each case with native stand-ins and records the reusable driver's exact normalized result.
/// The machine records a driver called as a library reads.
#[path = "../machine_records_of_a_case/a_library_call_reads_this_cases_machine_records.rs"]
mod machine_records;

use crate::case_files::{
    list_log_files,
    make_snapshot_placeholders,
    write_case_files,
};
use crate::recording_reporter::RecordingReporter;
use crate::support::{
    install_stand_ins,
    materialize,
    normalize,
    object_of,
    read_calls,
    text_field,
    write_answers,
};
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    ProgramRunner,
    SupervisorProgramRunner,
};
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use git_policy_cli_e2e::check_guest_cancel_and_settle::{
    DriverEnvironment,
    ProcessEnvironment,
    driver_options_from_command,
    parse_driver_command,
    resolve_driver_invocation,
    run_driver,
};
use git_policy_cli_e2e::guest_check_home::guest_child_environment;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::{
    Command,
    Stdio,
};
use std::time::Duration;

/// The stand-in directory name under one disposable scratch root.
const STAND_IN_BIN: &str = "bin";

/// A recording runner that delegates process work to the shared supervisor and captures visible output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordingRunner extends SupervisorProgramRunner { visibleStdout = ''; ... }
/// ```
pub struct RecordingRunner {
    /// The production supervisor runner for logged,
    /// quiet and host commands.
    supervisor: SupervisorProgramRunner,
    /// The complete child environment used when a visible step is captured.
    environment: Vec<(String, String)>,
    /// Standard output captured from visible recipe steps.
    pub visible_stdout: String,
    /// Standard error captured from visible recipe steps.
    pub visible_stderr: String,
}

impl RecordingRunner {
    /// Build a recording runner over one complete child environment.
    pub fn new(environment: Vec<(String, String)>) -> RecordingRunner {
        // Construct the production supervisor with the same environment.
        let supervisor: SupervisorProgramRunner =
            SupervisorProgramRunner::with_environment(environment.clone());
        return RecordingRunner {
            supervisor,
            environment,
            visible_stdout: String::new(),
            visible_stderr: String::new(),
        };
    }
}

impl ProgramRunner for RecordingRunner {
    /// Run one logged step through the production supervisor.
    fn run_step(
        &mut self,
        request: &GuestStepCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Delegate the logged step unchanged.
        return self.supervisor.run_step(request);
    }

    /// Run one quiet step through the production supervisor.
    fn run_quiet(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Delegate the quiet step unchanged.
        return self.supervisor.run_quiet(request);
    }

    /// Capture one visible step's streams with the shared bounded capture.
    fn run_visible(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Build the visible command with the case's complete child environment.
        let mut command: Command = Command::new(request.program.as_str());
        command.args(request.argument_words.as_slice());
        command.env_clear();
        for (name, value) in &self.environment {
            command.env(name, value);
        }
        command.stdin(Stdio::null());
        let limit: Duration =
            Duration::from_millis(u64::try_from(request.timeout_milliseconds).unwrap_or(0));
        return match output_of_within_bound(&mut command, limit) {
            Ok(done) => {
                // Append the child's two streams in call order.
                self.visible_stdout
                    .push_str(String::from_utf8_lossy(done.stdout.as_slice()).as_ref());
                self.visible_stderr
                    .push_str(String::from_utf8_lossy(done.stderr.as_slice()).as_ref());
                Ok(done.status.code().unwrap_or(-1))
            }
            Err(error) if error.kind() == std::io::ErrorKind::TimedOut => Ok(-1),
            Err(error) => Err(GuestScriptRefusal::plain(error.to_string())),
        };
    }

    /// Run one host query through the production supervisor.
    fn run_host(
        &mut self,
        request: &GuestHostCommandRequest,
    ) -> Result<GuestHostCommandOutcome, GuestScriptRefusal> {
        // Delegate the captured host query unchanged.
        return self.supervisor.run_host(request);
    }
}

/// Run one captured case through the reusable module and record its normalized result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await runCase(case);
/// ```
pub fn run_captured_case(
    case: &Value,
    scratch_root: &Path,
) -> Value {
    // Prepare the disposable case folder, stand-ins and seed material.
    let name: String = text_field(case, "name").to_owned();
    let case_dir: PathBuf = scratch_root.join(name.as_str());
    fs::create_dir_all(case_dir.as_path()).expect("case folder is created");
    fs::set_permissions(case_dir.as_path(), fs::Permissions::from_mode(0o700))
        .expect("case folder mode is set");
    let bin_dir: PathBuf = scratch_root.join(STAND_IN_BIN);
    install_stand_ins(bin_dir.as_path());
    let repo_root: PathBuf = case_dir.join("repo");
    let package_root: PathBuf = repo_root.join("package");
    let input: &Value = &case["input"];
    // Materialize the input's placeholders for this disposable folder.
    let input_materialized: Value = materialize(input, case_dir.as_path(), repo_root.as_path());
    write_answers(case_dir.as_path(), &input_materialized["answers"]);
    write_case_files(
        case_dir.as_path(),
        input_materialized["files"]
            .as_object()
            .expect("case files are an object"),
    );
    let expected_calls: &Value = &case["expected"]["calls"];
    if expected_calls
        .as_array()
        .expect("expected calls are a list")
        .iter()
        .any(|call| return call["program"].as_str() == Some("tar"))
    {
        make_snapshot_placeholders(package_root.as_path(), case_dir.join("context").as_path());
    }
    // Build the case's complete process environment and injected driver environment.
    let home_dir: PathBuf = scratch_root.join("home");
    let runtime_dir: PathBuf = scratch_root.join("runtime");
    let tmp_dir: PathBuf = scratch_root.join("tmp");
    for folder in [home_dir.as_path(), runtime_dir.as_path(), tmp_dir.as_path()] {
        fs::create_dir_all(folder).expect("environment folder is created");
    }
    let mut variables: BTreeMap<String, String> = BTreeMap::new();
    variables.insert(String::from("PATH"), bin_dir.to_string_lossy().into_owned());
    variables.insert(
        String::from("HOME"),
        home_dir.to_string_lossy().into_owned(),
    );
    variables.insert(
        String::from("XDG_RUNTIME_DIR"),
        runtime_dir.to_string_lossy().into_owned(),
    );
    variables.insert(
        String::from("TMPDIR"),
        tmp_dir.to_string_lossy().into_owned(),
    );
    variables.insert(String::from("LANG"), String::from("C"));
    variables.insert(String::from("LC_ALL"), String::from("C"));
    variables.insert(
        String::from("GUEST_CANCEL_SETTLE_CASE"),
        case_dir.to_string_lossy().into_owned(),
    );
    if let Some(extra) = input_materialized["env"].as_object() {
        for (key, value) in extra {
            if let Some(text) = value.as_str() {
                variables.insert(key.clone(), text.to_owned());
            }
        }
    }
    machine_records::a_library_call_reads_this_cases_machine_records(
        Path::new(
            variables
                .get("HOME")
                .expect("the case names a home")
                .as_str(),
        ),
        variables
            .get("MVM_PROVIDER_RECORDS_DIR")
            .map(String::as_str),
    );
    let process_environment: ProcessEnvironment = ProcessEnvironment {
        variables,
    };
    let driver_environment: DriverEnvironment =
        DriverEnvironment::from_process_environment(&process_environment);
    // Parse captured argv and record the resolved log folder before backend refusal.
    let argv: Vec<String> = input_materialized["argv"]
        .as_array()
        .expect("case argv is a list")
        .iter()
        .map(|word| return word.as_str().unwrap_or("").to_owned())
        .collect();
    let command = parse_driver_command(argv.as_slice()).expect("captured argv parses with clap");
    let options = driver_options_from_command(&command, package_root.as_path());
    let actual_log_dir: String = options.log_dir.clone();
    let invocation =
        resolve_driver_invocation(&command, package_root.as_path(), &driver_environment);
    let child_environment: Vec<(String, String)> =
        match guest_child_environment(&process_environment.variables)
            .expect("child environment resolves")
        {
            Some(child_variables) => child_variables,
            None => process_environment.variables.clone().into_iter().collect(),
        };
    let mut runner: RecordingRunner = RecordingRunner::new(child_environment);
    let mut prepared =
        git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests::new();
    let mut reporter: RecordingReporter = RecordingReporter::default();
    let outcome: Result<(), GuestScriptRefusal> = match invocation {
        Ok(resolved) => run_driver(
            &resolved,
            package_root.as_path(),
            &mut runner,
            &mut prepared,
            &mut reporter,
        ),
        Err(error) => Err(error),
    };
    // Assemble streams in process order: visible child output, reporter lines, final refusal.
    let mut stdout_text: String = runner.visible_stdout.clone();
    stdout_text.push_str(reporter.stdout.as_str());
    let mut stderr_text: String = runner.visible_stderr.clone();
    stderr_text.push_str(reporter.stderr.as_str());
    if let Err(error) = &outcome {
        stderr_text.push_str(format!("{}: {}\n", error.name(), error.message()).as_str());
    }
    let exit_code: i32 = if outcome.is_ok() { 0 } else { 1 };
    // Normalize all actual strings back to `<case>` and `<repo>`.
    let log_dir_path: PathBuf = PathBuf::from(actual_log_dir.as_str());
    let log_exists: bool = log_dir_path.is_dir();
    let log_mode: Value = if log_exists {
        Value::from(
            fs::metadata(log_dir_path.as_path())
                .expect("log folder metadata is readable")
                .permissions()
                .mode() as u64
                & 0o777,
        )
    } else {
        Value::Null
    };
    let snapshot_dir: PathBuf = log_dir_path.join("snapshot");
    let calls_value: Value = normalize(
        &Value::Array(read_calls(case_dir.as_path())),
        case_dir.as_path(),
        repo_root.as_path(),
    );
    let log_entries: Value = normalize(
        &Value::Array(list_log_files(log_dir_path.as_path())),
        case_dir.as_path(),
        repo_root.as_path(),
    );
    return object_of(vec![
        ("exitCode", Value::from(exit_code)),
        (
            "stdout",
            normalize(
                &Value::String(stdout_text),
                case_dir.as_path(),
                repo_root.as_path(),
            ),
        ),
        (
            "stderr",
            normalize(
                &Value::String(stderr_text),
                case_dir.as_path(),
                repo_root.as_path(),
            ),
        ),
        ("calls", calls_value),
        (
            "logDir",
            normalize(
                &Value::String(actual_log_dir),
                case_dir.as_path(),
                repo_root.as_path(),
            ),
        ),
        ("logDirExists", Value::Bool(log_exists)),
        ("logDirMode", log_mode),
        ("snapshotExists", Value::Bool(snapshot_dir.is_dir())),
        (
            "snapshotStaleExists",
            Value::Bool(snapshot_dir.join("stale.txt").exists()),
        ),
        ("logEntries", log_entries),
    ]);
}
