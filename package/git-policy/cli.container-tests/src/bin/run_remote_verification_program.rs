//! The rented gate program entry point:
//! parses the command line with clap and runs the whole
//! gate program through the production program operations.

use std::env;
use std::path::Path;
use std::process::ExitCode;

use clap::Parser;

use git_policy_cli_container_tests::remote_verdict_console::ProcessConsole;
use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_production_program::SystemProgramOperations;
use git_policy_cli_container_tests::remote_verdict_program::{
    GATE_SCRATCH_ROOT,
    GateProgramEnvironment,
    crate_directory,
    run_the_gate_program,
};
use git_policy_cli_container_tests::remote_verdict_script_constants::GATE_IMAGE_TAG_VARIABLE;

/// The command line flags of the rented gate program.
#[derive(Debug, Parser)]
#[command(
    name = "run_remote_verification_program",
    about = "Runs the rented gate program: PID-namespace controls, images, suite and Clippy.",
    disable_version_flag = true
)]
struct RunRemoteVerificationProgramCommand {}

/// Read the environment the gate program reads.
fn environment_of_process() -> GateProgramEnvironment {
    return GateProgramEnvironment {
        image_tag: env::var(GATE_IMAGE_TAG_VARIABLE).ok(),
    };
}

/// Parse the command line with clap and run the production gate program.
fn run_command_line(raw_args: &[String]) -> Result<i32, RemoteVerdictError> {
    let mut words: Vec<String> = Vec::with_capacity(raw_args.len() + 1);
    words.push(String::from("run_remote_verification_program"));
    words.extend(raw_args.iter().cloned());
    let parsed = match RunRemoteVerificationProgramCommand::try_parse_from(words) {
        Ok(parsed) => parsed,
        Err(error) => {
            if error.use_stderr() {
                return Err(RemoteVerdictError::plain(error.to_string()));
            }
            print!("{error}");
            return Ok(0);
        }
    };
    let _parsed = parsed;
    let operations: SystemProgramOperations = SystemProgramOperations::new();
    let mut console: ProcessConsole = ProcessConsole;
    return run_the_gate_program(
        &operations,
        &environment_of_process(),
        crate_directory().as_path(),
        Path::new(GATE_SCRATCH_ROOT),
        &mut console,
    );
}

/// Process entry point carrying the gate program's status.
fn main() -> ExitCode {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    match run_command_line(raw_args.as_slice()) {
        Ok(status) => {
            let code: u8 = u8::try_from(status).unwrap_or(1);
            return ExitCode::from(code);
        }
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::from(1);
        }
    }
}
