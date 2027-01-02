//! CLI refusal checks and the bounded native adapter controls.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::guest_options_backend::{
    GuestBackendKind, guest_backend_of,
};
use git_policy_cli_container_tests::remote_machine_program_runner::{
    CliRemoteMachineProgramRunner, RemoteMachineProgramRunner,
};
use git_policy_cli_container_tests::remote_machine_recipe_step::run_guest_recipe_step;
use git_policy_cli_container_tests::release_smoke_running_a_command::CommandOutcome;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

/// A stand-in for the recipe and its `mvm` that writes one log and refuses.
struct RefusingMvmRunner {
    log_name: String,
    refusal: String,
    include_in_recipe_output: bool,
}

impl RemoteMachineProgramRunner for RefusingMvmRunner {
    fn run_command(
        &mut self,
        program: &str,
        args: &[String],
        _timeout_milliseconds: i64,
    ) -> CommandOutcome {
        assert_eq!(program, "node");
        let log_dir_at: usize = args
            .iter()
            .position(|word| return word == "--log-dir")
            .expect("recipe names its log directory");
        let log_dir: &str = args
            .get(log_dir_at.saturating_add(1))
            .expect("log directory value");
        fs::write(
            PathBuf::from(log_dir).join(self.log_name.as_str()),
            format!("{}\n", self.refusal),
        )
        .expect("the stand-in writes its log");
        let stderr: String = if self.include_in_recipe_output {
            format!("{}\nError: the recipe failed\n", self.refusal)
        } else {
            format!("Error: mvm exited 1; see {}\n", self.log_name)
        };
        return CommandOutcome {
            status: 1,
            stdout: String::new(),
            stderr,
            timed_out: false,
            problem: None,
        };
    }
}

/// Call the recipe step runner with one stand-in outcome.
fn refused_recipe_step(
    step: &str,
    log_name: &str,
    refusal: &str,
    include_in_recipe_output: bool,
) -> String {
    let scratch: tempfile::TempDir = scratch_dir("recipe-refusal");
    let backend = guest_backend_of(GuestBackendKind::Gcloud);
    let mut runner = RefusingMvmRunner {
        log_name: log_name.to_owned(),
        refusal: refusal.to_owned(),
        include_in_recipe_output,
    };
    let error = run_guest_recipe_step(
        &mut runner,
        "qc-1",
        scratch.path().to_string_lossy().as_ref(),
        step,
        &[],
        &backend,
        &mut |_line: &str| {},
    )
    .expect_err("a refused recipe step fails");
    assert_eq!(error.name(), "GuestDriverError");
    return error.message().to_owned();
}

fn scratch_dir(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("remote-machine-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("fixture base");
    let name: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(name.as_str())
        .tempdir_in(base.as_path())
        .expect("scratch dir");
}

fn run_cli(args: &[&str]) -> std::process::Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_manage_remote_machine"));
    for argument in args {
        command.arg(argument);
    }
    command.env_remove("DBUS_SESSION_BUS_ADDRESS");
    command.env_remove("MVM_BACKEND");
    return output_of_within_bound(&mut command, Duration::from_secs(30))
        .expect("CLI finishes within its bound");
}

#[test]
fn cli_refuses_unknown_action_with_the_rented_machine_sentence() {
    let output = run_cli(&["nonsense", "zh-r1"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(stderr.contains(
        "RentedMachineError: 'nonsense' is no action: a rented machine runs check, clippy, test or test-binary, and the machine's name follows it"
    ));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
}

#[test]
fn cli_refuses_unknown_backend_before_reaching_a_provider() {
    let output = run_cli(&["check", "--backend", "nonsense", "zh-r1"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(stderr.contains(
        "Error: unknown backend 'nonsense': a guest driver drives libvirt, beam, ovh, gcloud, auto, and MVM_BACKEND or --backend must name one of those"
    ));
}

#[test]
fn cli_refuses_destroy_as_an_action() {
    let output = run_cli(&["destroy", "zh-r1"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(stderr.contains(
        "RentedMachineError: 'destroy' is no action: a rented machine runs check, clippy, test or test-binary, and the machine's name follows it"
    ));
}

#[test]
fn cli_prints_its_own_help() {
    let output = run_cli(&["--help"]);
    assert_eq!(output.status.code(), Some(0));
    let stdout: String = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(stdout.contains("manage_remote_machine"));
    assert!(stdout.contains("WORDS"));
}

#[test]
fn bounded_native_adapter_keeps_program_arguments_and_streams() {
    let scratch = scratch_dir("native-adapter");
    let outcome: Value = serde_json::from_str(
        "{\"stdout\":\"listed\\n\",\"stderr\":\"warning\\n\",\"status\":0,\"signal\":null}",
    )
    .expect("outcome JSON");
    fs::write(
        scratch.path().join("outcome.json"),
        serde_json::to_string(&outcome).expect("outcome serializes"),
    )
    .expect("outcome file");
    symlink(
        PathBuf::from(env!("CARGO_BIN_EXE_respond_to_cargo_probe")),
        scratch.path().join("mvm"),
    )
    .expect("native fake link");
    let mut runner =
        CliRemoteMachineProgramRunner::with_program_directory(scratch.path().to_path_buf());
    let args: Vec<String> = vec![
        String::from("--backend"),
        String::from("ovh"),
        String::from("list"),
        String::from("--prefix"),
        String::from("zh-"),
    ];
    let answer = runner.run_command("mvm", args.as_slice(), 30_000);
    assert_eq!(answer.status, 0);
    assert_eq!(answer.stdout, "listed\n");
    assert_eq!(answer.stderr, "warning\n");
    assert!(!answer.timed_out);
    assert_eq!(answer.problem, None);
    let invocation_text: String =
        fs::read_to_string(scratch.path().join("invocation.json")).expect("invocation record");
    let invocation: Value = serde_json::from_str(&invocation_text).expect("invocation JSON");
    assert_eq!(
        invocation["args"],
        serde_json::to_value(&args).expect("args JSON")
    );
    assert!(invocation["cwd"].as_str().is_some());
}

#[test]
fn bounded_native_adapter_refuses_a_missing_program_with_node_text() {
    let scratch = scratch_dir("native-adapter-missing");
    let mut runner =
        CliRemoteMachineProgramRunner::with_program_directory(scratch.path().to_path_buf());
    let answer = runner.run_command("mvm", &[String::from("list")], 5_000);
    assert_eq!(answer.status, -1);
    assert!(!answer.timed_out);
    assert_eq!(answer.stdout, "");
    assert_eq!(answer.stderr, "");
    assert_eq!(answer.problem.as_deref(), Some("spawn mvm ENOENT"));
}

#[test]
fn bounded_native_adapter_stops_a_slow_program_within_its_deadline() {
    let mut runner = CliRemoteMachineProgramRunner::new();
    let started: Instant = Instant::now();
    let answer = runner.run_command("sleep", &[String::from("30")], 100);
    let elapsed: Duration = started.elapsed();
    assert!(answer.timed_out);
    assert_eq!(answer.status, -1);
    assert_eq!(answer.problem, None);
    assert!(
        elapsed < Duration::from_secs(5),
        "adapter returned after {elapsed:?}"
    );
}

/// The failed step's message holds the last lines its stand-in `mvm` wrote.
#[test]
fn a_refused_create_step_holds_the_last_lines_its_mvm_wrote() {
    let message: String = refused_recipe_step(
        "create",
        "mvm-create.log",
        "mvm: The zone has no capacity for n4-highcpu-4\nmvm: try another region later",
        false,
    );
    assert!(
        message.contains("the guest recipe's create step exited 1"),
        "{message}"
    );
    assert!(
        message.contains("mvm: The zone has no capacity for n4-highcpu-4"),
        "{message}"
    );
    assert!(
        message.contains("mvm: try another region later"),
        "{message}"
    );
}

/// The failed step's message masks an account name,
/// a mail address and a project name.
#[test]
fn a_refused_step_masks_provider_sensitive_values() {
    let message: String = refused_recipe_step(
        "create",
        "mvm-create.log",
        "mvm: account operator for operator@example.com in project blue-example-project was refused\nmvm: quota exceeded",
        true,
    );
    assert!(message.contains("quota exceeded"), "{message}");
    assert!(!message.contains("operator@example.com"), "{message}");
    assert!(!message.contains("blue-example-project"), "{message}");
    assert!(!message.contains("account operator "), "{message}");
    assert!(message.contains("<masked>"), "{message}");
    assert!(message.contains("bl..."), "{message}");
}

/// A long step's log lines reach the report while the step is still running.
#[test]
fn a_running_step_reports_log_lines_before_it_ends() {
    let scratch: tempfile::TempDir = scratch_dir("streaming-log");
    let log_path: PathBuf = scratch.path().join("mvm-create.log");
    let log_text: String = log_path.to_string_lossy().into_owned();
    let log_directory: String = scratch.path().to_string_lossy().into_owned();
    let mut runner = CliRemoteMachineProgramRunner::new();
    let mut reported: Vec<(String, Duration)> = Vec::new();
    let started: Instant = Instant::now();
    let mut on_line = |line: &str| {
        reported.push((line.to_owned(), started.elapsed()));
    };
    let args: Vec<String> = vec![
        String::from("-c"),
        format!(
            "printf 'mvm: waiting for room\\n' > '{}'; sleep 0.8; printf 'mvm: room found\\n' >> '{}'",
            log_text, log_text
        ),
        String::from("sh"),
        String::from("--log-dir"),
        log_directory,
    ];
    let outcome: CommandOutcome =
        runner.run_command_with_lines("sh", args.as_slice(), 5_000, &mut on_line);
    let total: Duration = started.elapsed();
    assert_eq!(outcome.status, 0, "{outcome:?}");
    assert!(
        reported
            .iter()
            .any(|(line, _)| return line == "mvm: waiting for room"),
        "{reported:?}"
    );
    let first_at: Duration = reported
        .iter()
        .find(|(line, _)| return line == "mvm: waiting for room")
        .expect("the first line was reported")
        .1;
    assert!(
        first_at + Duration::from_millis(300) < total,
        "first line at {first_at:?} of {total:?}"
    );
}

/// Prepare and destroy refuse with the reason their stand-in wrote the same way.
#[test]
fn prepare_and_destroy_steps_hold_the_last_lines_they_wrote() {
    for (step, log_name, reason) in [
        ("prepare", "guest-prepare.log", "mvm: prepare refused"),
        ("destroy", "mvm-destroy.log", "mvm: destroy refused"),
    ] {
        let message: String = refused_recipe_step(step, log_name, reason, false);
        assert!(
            message.contains(&format!("the guest recipe's {step} step exited 1")),
            "{message}"
        );
        assert!(message.contains(reason), "{message}");
    }
}
