//! Built executable caller helper for the ZFS doctor CLI tests.

use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

/// The bound one CLI child gets before it is stopped.
pub const CLI_CHILD_BOUND: Duration = Duration::from_secs(30);

/// What one CLI child run answered.
pub struct CliOutcome {
    /// Exit code,
    /// or minus one when a signal ended the child.
    pub status: i32,
    /// Standard output text.
    pub stdout: String,
    /// Standard error text.
    pub stderr: String,
}

/// Run the built doctor executable in one disposable case.
pub fn run_cli_binary(
    case_directory: &Path,
    argv: &[String],
    environment: &[(String, String)],
) -> CliOutcome {
    let mut command: Command = Command::new(env!("CARGO_BIN_EXE_check_guest_doctor"));
    command.args(argv);
    command.current_dir(case_directory);
    command.env_clear();
    for (name, value) in environment {
        command.env(name, value);
    }
    let output = output_of_within_bound(&mut command, CLI_CHILD_BOUND)
        .expect("the doctor executable runs and ends within its bound");
    return CliOutcome {
        status: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(output.stdout.as_slice()).into_owned(),
        stderr: String::from_utf8_lossy(output.stderr.as_slice()).into_owned(),
    };
}
