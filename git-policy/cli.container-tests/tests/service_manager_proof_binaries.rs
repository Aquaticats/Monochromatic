//! What:
//!  Exercises the actual proof binaries on their command-line rejection paths.
//! Why:
//!  Both commands must refuse missing options with the captured usage sentence
//!  before any machine,
//!  container or external program starts;
//!  these tests run the built binaries through the shared supervisor under a short bound.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const ran = await runCommand({ command: 'node', args: ['bin/service-manager-proof.ts'], capture: true, allowFailure: true });
//! ```

use monochromatic_empty_home as _;

use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::process::{
    Command,
    Output,
    Stdio,
};
use std::time::Duration;

/// Run one proof binary with the given words under a short ceiling.
fn run_binary(
    binary: &str,
    words: &[&str],
) -> Output {
    let mut command = Command::new(binary);
    command.args(words);
    command.stdin(Stdio::null());
    return output_of_within_bound(&mut command, Duration::from_secs(10))
        .expect("proof binary starts and finishes");
}

/// Assert a refusal exits one,
/// prints nothing on stdout and the usage on stderr.
fn assert_usage_refusal(
    output: &Output,
    usage: &str,
) {
    assert_eq!(output.status.code(), Some(1));
    assert!(
        output.stdout.is_empty(),
        "stdout is empty: {:?}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert_eq!(
        String::from_utf8_lossy(&output.stderr),
        format!("{usage}\n")
    );
}

#[test]
fn reload_proof_binary_refuses_missing_options_with_captured_usage() {
    let binary: &str = env!("CARGO_BIN_EXE_service_manager_proof");
    let usage: &str = "Usage: pants --no-pantsd run //package/git-policy/cli:test.service-manager -- --image <tag> --main-wrapper <path> [--units <count>] [--probe-deadline <value>]";
    assert_usage_refusal(&run_binary(binary, &[]), usage);
    assert_usage_refusal(&run_binary(binary, &["--image", "img"]), usage);
    assert_usage_refusal(&run_binary(binary, &["--main-wrapper", "/opt/main"]), usage);
}

#[test]
fn install_proof_binary_refuses_missing_or_equals_options_with_captured_usage() {
    let binary: &str = env!("CARGO_BIN_EXE_service_manager_install_proof");
    let usage: &str = "Usage: pants --no-pantsd run //package/git-policy/cli:test.service-manager.install -- --image <tag> --older-wrapper <path> [--candidate-wrapper <path>]";
    assert_usage_refusal(&run_binary(binary, &[]), usage);
    assert_usage_refusal(&run_binary(binary, &["--image", "localhost/x"]), usage);
    assert_usage_refusal(
        &run_binary(
            binary,
            &["--image=localhost/x", "--older-wrapper", "/opt/old"],
        ),
        usage,
    );
    assert_usage_refusal(&run_binary(binary, &["--image"]), usage);
}

#[test]
fn reload_proof_binary_collects_clap_raw_words_without_touching_machine_commands() {
    let raw: Vec<String> = vec![
        String::from("--image"),
        String::from("img"),
        String::from("--main-wrapper"),
        String::from("/opt/main"),
        String::from("--unknown"),
        String::from("value"),
    ];
    let collected: Vec<String> =
        git_policy_cli_container_tests::service_manager_proof_cli::raw_command_arguments(
            "service-manager-proof",
            raw.as_slice(),
        )
        .expect("clap collects all raw words");
    assert_eq!(collected, raw);
}
