//! What:
//!  Shortened podman query controls for the deadline,
//!  capture-limit and signal refusal branches.
//! Why:
//!  The TypeScript deadline and capture-limit branches are too slow or large to capture live,
//!  so native stand-in runs keep the production refusal sentences and class names.

/// Import the shared scratch directory helper.
use super::scratch_directory;
/// Import the production capture limit constant.
use git_policy_cli_container_tests::gate_profile_constants::CAPTURE_LIMIT_BYTES;
/// Import the production podman reporter seam under test.
use git_policy_cli_container_tests::gate_profile_podman_report::{
    PlainPodmanSecurity,
    PodmanSecurityReporter,
};
/// Import file writing for the stand-in answer record.
use std::fs;
/// Import path types for the disposable answer file.
use std::path::{
    Path,
    PathBuf,
};
/// Import the duration type for shortened query ceilings.
use std::time::Duration;

/// Write one stand-in answer JSON file for a shortened control.
///
/// What:
///     writes the provided JSON text into the disposable folder.
/// Why:
///     the stand-in reads its recorded stdout,
///     stderr,
///     status and signal from this file.
fn write_answer(
    directory: &Path,
    answer_text: &str,
) -> PathBuf {
    let answer_path: PathBuf = directory.join("podman-answer.json");
    fs::write(answer_path.as_path(), answer_text.as_bytes()).expect("control answer writes");
    return answer_path;
}

/// Build one child-only environment naming the answer file.
///
/// What:
///     returns the environment pair list the stand-in needs.
/// Why:
///     the production reporter clears the inherited environment before setting these pairs.
fn answer_environment(answer_path: &Path) -> Vec<(String, String)> {
    let environment: Vec<(String, String)> = vec![(
        "GATE_PROFILE_PODMAN_ANSWER_PATH".to_string(),
        answer_path.to_string_lossy().into_owned(),
    )];
    return environment;
}

/// Exercise the podman query deadline,
/// capture-limit and signal refusal branches cheaply.
///
/// What:
///     runs a native stand-in with a 50 ms ceiling and a 500 ms sleep,
///     runs it with a 256-byte output and a 128-byte capture limit,
///     and runs it signaling itself with SIGTERM.
/// Why:
///     every production podman refusal branch is shown to fail on its planted condition.
pub fn run_podman_command_negative_controls() {
    let stand_in_program: &str = env!("CARGO_BIN_EXE_gate_profile_podman_stand_in");
    let timeout_scratch = scratch_directory("gate-profile-podman-timeout");
    let timeout_answer: PathBuf = write_answer(
        timeout_scratch.path(),
        "{\"stdout\":\"\",\"stderr\":\"\",\"status\":0,\"sleepMilliseconds\":500}",
    );
    let timeout_environment: Vec<(String, String)> = answer_environment(timeout_answer.as_path());
    let timeout_runner: PlainPodmanSecurity = PlainPodmanSecurity::with_program_and_limits(
        stand_in_program,
        Duration::from_millis(50),
        CAPTURE_LIMIT_BYTES,
    );
    match timeout_runner.report(Some(timeout_environment.as_slice())) {
        Ok(_text) => panic!("a sleeping podman must meet its deadline"),
        Err(error) => {
            assert_eq!(error.name(), "CommandStoppedAtItsDeadlineError");
            assert_eq!(
                error.to_string(),
                "podman info was still running after 50 ms, the bound it is given, so it and everything it started were stopped."
            );
        }
    }
    let overflow_scratch = scratch_directory("gate-profile-podman-overflow");
    let repeated: String = "x".repeat(256);
    let overflow_text: String = format!(
        "{{\"stdout\":\"{}\",\"stderr\":\"\",\"status\":0}}",
        repeated
    );
    let overflow_answer: PathBuf = write_answer(overflow_scratch.path(), overflow_text.as_str());
    let overflow_environment: Vec<(String, String)> = answer_environment(overflow_answer.as_path());
    let overflow_runner: PlainPodmanSecurity =
        PlainPodmanSecurity::with_program_and_limits(stand_in_program, Duration::from_secs(5), 128);
    match overflow_runner.report(Some(overflow_environment.as_slice())) {
        Ok(_text) => panic!("an output stream past the capture limit must refuse"),
        Err(error) => {
            assert_eq!(error.name(), "NativeVerificationError");
            assert_eq!(
                error.to_string(),
                "podman info produced more than 128 bytes on one output stream."
            );
        }
    }
    let signal_scratch = scratch_directory("gate-profile-podman-signal");
    let signal_answer: PathBuf = write_answer(
        signal_scratch.path(),
        "{\"stdout\":\"\",\"stderr\":\"\",\"status\":0,\"signal\":\"SIGTERM\"}",
    );
    let signal_environment: Vec<(String, String)> = answer_environment(signal_answer.as_path());
    let signal_runner: PlainPodmanSecurity = PlainPodmanSecurity::with_program(stand_in_program);
    match signal_runner.report(Some(signal_environment.as_slice())) {
        Ok(_text) => panic!("a signal-ended podman must refuse"),
        Err(error) => {
            assert_eq!(error.name(), "NativeVerificationError");
            assert_eq!(
                error.to_string(),
                "podman info failed (status none, signal SIGTERM). "
            );
        }
    }
}
