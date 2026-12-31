//! The rented gate program entry point:
//! parses the command line with clap and runs the whole gate program through the production program operations.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the process argument and environment readers.
///
/// What:
///     `env` reads the process arguments and one named environment variable;
///     its sibling `std::env::var_os` returns bytes that need not be UTF-8.
/// Why:
///     `main` gathers the raw arguments and `environment_of_process` reads the gate image tag variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2); process.env.GIT_POLICY_NATIVE_IMAGE_TAG;
/// ```
use std::env;
/// Import the borrowed path type.
///
/// What:
///     `Path` is a borrowed filesystem path;
///     its sibling `PathBuf` is an owned path for one that must outlive the call that made it.
/// Why:
///     `run_command_line` lends the scratch root path and the crate folder path to the gate program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scratchRoot = path;
/// ```
use std::path::Path;
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     `main` turns the gate program's status into one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// Import clap's argument parsing derive.
///
/// What:
///     `Parser` derives the option reader from a struct's fields;
///     its sibling `Command` builds a parser by hand.
/// Why:
///     `RunRemoteVerificationProgramCommand` takes no options
///     but still refuses an unexpected word with clap's own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'commander';
/// ```
use clap::Parser;

/// Import the process console the gate program answers through.
///
/// What:
///     `ProcessConsole` is this process's own standard output and error with the system clock;
///     its sibling a captured console is for tests that compare lines.
/// Why:
///     `run_command_line` hands one to the gate program so its lines reach the caller's terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProcessConsole } from './remote-verdict-console.ts';
/// ```
use git_policy_cli_container_tests::remote_verdict_console::ProcessConsole;
/// Import the refusal type of a rented gate call.
///
/// What:
///     `RemoteVerdictError` is one refusal with its stable class name and sentence.
/// Why:
///     `run_command_line` answers clap's error for an unexpected argument as one,
///     and `main` prints its sentence to standard error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RemoteVerdictError } from './remote-verdict-error.ts';
/// ```
use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
/// Import the production operations of the gate program.
///
/// What:
///     `SystemProgramOperations` runs the gate program's controls,
///     image builds and suites through the real tools.
/// Why:
///     `run_command_line` hands it to the gate program,
///     so this binary runs the real gate rather than a scripted stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SystemProgramOperations } from './remote-verdict-production-program.ts';
/// ```
use git_policy_cli_container_tests::remote_verdict_production_program::SystemProgramOperations;
/// Import the gate program's inputs and its tested entry point.
///
/// What:
///     `GATE_SCRATCH_ROOT` is the folder the gate's scratch folders are made in,
///     `GateProgramEnvironment` the environment values the program reads,
///     `crate_directory` this crate's own folder,
///     and `run_the_gate_program` runs the whole gate from the first control to Clippy's status;
///     their siblings are the individual controls the program runs in order.
/// Why:
///     `run_command_line` builds the environment and hands all four to the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GATE_SCRATCH_ROOT, runTheGateProgram } from './remote-verdict-program.ts';
/// ```
use git_policy_cli_container_tests::remote_verdict_program::{
    GATE_SCRATCH_ROOT,
    GateProgramEnvironment,
    crate_directory,
    run_the_gate_program,
};
/// Import the environment variable naming the gate image tag.
///
/// What:
///     `GATE_IMAGE_TAG_VARIABLE` is the name of the variable a run sets to choose which image tag the gate uses.
/// Why:
///     `environment_of_process` reads exactly that variable,
///     so the name is stated once for the program and its control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GATE_IMAGE_TAG_VARIABLE = 'GIT_POLICY_NATIVE_IMAGE_TAG';
/// ```
use git_policy_cli_container_tests::remote_verdict_script_constants::GATE_IMAGE_TAG_VARIABLE;

/// The command line flags of the rented gate program.
#[derive(Debug, Parser)]
#[command(
    name = "run_remote_verification_program",
    about = "Runs the rented gate program: PID-namespace controls, images, suite and Clippy.",
    disable_version_flag = true
)]
struct RunRemoteVerificationProgramCommand {
    /// The nextest hash partition of the suite this share runs.
    #[arg(long = "suite-partition", value_name = "EXPR")]
    suite_partition: Option<String>,
    /// The file this share writes its image's full test list to.
    #[arg(long = "suite-test-list-file", value_name = "PATH")]
    suite_test_list_file: Option<String>,
    /// Skip the four PID-namespace controls in this job.
    #[arg(long = "without-pid-namespace-controls")]
    without_pid_namespace_controls: bool,
    /// Skip the suite stage in this job.
    #[arg(long = "without-suite")]
    without_suite: bool,
    /// Skip the Clippy stage in this job.
    #[arg(long = "without-clippy")]
    without_clippy: bool,
}

/// Read the environment the gate program reads.
fn environment_of_process(command: &RunRemoteVerificationProgramCommand) -> GateProgramEnvironment {
    return GateProgramEnvironment {
        image_tag: env::var(GATE_IMAGE_TAG_VARIABLE).ok(),
        suite_partition: command.suite_partition.clone(),
        suite_test_list_file: command.suite_test_list_file.clone(),
        run_pid_namespace_controls: !command.without_pid_namespace_controls,
        run_suite: !command.without_suite,
        run_clippy: !command.without_clippy,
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
    let environment: GateProgramEnvironment = environment_of_process(&parsed);
    let operations: SystemProgramOperations = SystemProgramOperations::new();
    let mut console: ProcessConsole = ProcessConsole;
    return run_the_gate_program(
        &operations,
        &environment,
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
