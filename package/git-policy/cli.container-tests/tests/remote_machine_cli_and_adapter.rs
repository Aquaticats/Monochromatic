//! CLI refusal checks and the bounded native adapter controls.

use git_policy_cli_container_tests::remote_machine_program_runner::{
    CliRemoteMachineProgramRunner, RemoteMachineProgramRunner,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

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
        "RentedMachineError: 'nonsense' is no action: a rented machine runs check, clippy, test, test-binary or destroy, and the machine's name follows it"
    ));
    assert_eq!(String::from_utf8_lossy(&output.stdout), "");
}

#[test]
fn cli_refuses_unknown_backend_before_reaching_a_provider() {
    let output = run_cli(&["destroy", "--backend", "nonsense", "zh-r1"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(stderr.contains(
        "Error: unknown backend 'nonsense': a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those"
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
    let mut runner = CliRemoteMachineProgramRunner::with_program_directory(
        scratch.path().to_path_buf(),
    );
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
    assert_eq!(invocation["args"], serde_json::to_value(&args).expect("args JSON"));
    assert!(invocation["cwd"].as_str().is_some());
}

#[test]
fn bounded_native_adapter_refuses_a_missing_program_with_node_text() {
    let scratch = scratch_dir("native-adapter-missing");
    let mut runner = CliRemoteMachineProgramRunner::with_program_directory(
        scratch.path().to_path_buf(),
    );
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
    let answer = runner.run_command(
        "sleep",
        &[String::from("30")],
        100,
    );
    let elapsed: Duration = started.elapsed();
    assert!(answer.timed_out);
    assert_eq!(answer.status, -1);
    assert_eq!(answer.problem, None);
    assert!(
        elapsed < Duration::from_secs(5),
        "adapter returned after {elapsed:?}"
    );
}
